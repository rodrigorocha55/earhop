package dev.rodrigo.airswitch

import android.annotation.SuppressLint
import android.bluetooth.BluetoothA2dp
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothHeadset
import android.bluetooth.BluetoothManager
import android.bluetooth.BluetoothProfile
import android.content.Context
import android.media.session.MediaController
import android.net.wifi.WifiManager
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.InetAddress
import java.net.InetSocketAddress
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.concurrent.Executors

/** Log em memória, mostrado na tela do app. */
object AgentLog {
    private val lines = ArrayDeque<String>()
    private val fmt = SimpleDateFormat("HH:mm:ss.SSS", Locale.US)

    @Synchronized
    fun add(msg: String) {
        lines.addLast("[${fmt.format(Date())}] $msg")
        while (lines.size > 200) lines.removeFirst()
        android.util.Log.i("AirSwitch", msg)
    }

    @Synchronized
    fun text(): String = lines.joinToString("\n")
}

/**
 * Lógica do agente (mesmo protocolo do agente do Windows):
 *  - CLAIM <nome> por UDP broadcast na porta 47800 = "vou pegar o fone, soltem";
 *  - ao receber CLAIM de outro aparelho, solta o fone na hora.
 */
@SuppressLint("MissingPermission")
class Agent(private val ctx: Context, private val pauseAll: () -> Int = { 0 }) {
    companion object {
        const val UDP_PORT = 47800
        const val HTTP_PORT = 47801
        var instance: Agent? = null
    }

    /** Nome deste aparelho na rede (o nome que aparece nas Configurações). */
    val me: String = try {
        android.provider.Settings.Global.getString(ctx.contentResolver, android.provider.Settings.Global.DEVICE_NAME)
    } catch (e: Exception) { null } ?: android.os.Build.MODEL

    data class Peer(val kind: String, val seen: Long)
    /** Aparelhos vistos na rede (nome → tipo e quando). */
    val peers = java.util.concurrent.ConcurrentHashMap<String, Peer>()
    @Volatile var lastEvent: Pair<String, Long>? = null
    @Volatile private var lastReleasedBy: Pair<String, Long>? = null

    private val prefs = ctx.getSharedPreferences("earhop", Context.MODE_PRIVATE)
    /** Troca automática ligada? */
    var auto: Boolean
        get() = prefs.getBoolean("auto", true)
        set(v) { prefs.edit().putBoolean("auto", v).apply(); AgentLog.add("troca automática ${if (v) "ligada" else "desligada"}") }

    /** Avisos (balões): ao conectar o fone e ao abrir o estojo. */
    var noticeConnect: Boolean
        get() = prefs.getBoolean("notice_connect", true)
        set(v) { prefs.edit().putBoolean("notice_connect", v).apply() }
    var noticeCase: Boolean
        get() = prefs.getBoolean("notice_case", true)
        set(v) { prefs.edit().putBoolean("notice_case", v).apply() }

    /** Código do grupo (12 dígitos); criado na primeira vez. */
    var group: String
        get() = prefs.getString("group", null)?.let { Group.normalize(it) } ?: Group.newCode().also {
            prefs.edit().putString("group", it).apply()
            AgentLog.add("código do grupo criado: ${Group.pretty(it)}")
        }
        set(v) {
            val g = Group.normalize(v) ?: return
            prefs.edit().putString("group", g).apply()
            AgentLog.add("código do grupo alterado para ${Group.pretty(g)}")
        }

    /** Nome (ou parte do nome) do fone controlado. Padrão: "AirPods". */
    var headset: String
        get() = prefs.getString("headset", null)?.takeIf { it.isNotBlank() } ?: "AirPods"
        set(v) { prefs.edit().putString("headset", v.trim()).apply(); AgentLog.add("fone escolhido: ${v.trim()}") }

    /** Fones de ouvido / caixas Bluetooth pareados (para escolher na tela). */
    fun headsetChoices(): List<String> = adapter().bondedDevices
        .filter { it.bluetoothClass?.majorDeviceClass == android.bluetooth.BluetoothClass.Device.Major.AUDIO_VIDEO }
        .mapNotNull { it.name }
        .distinct()
        .sorted()

    /** Celular ou tablet (é o tipo que os outros aparelhos mostram). */
    val kind = if (ctx.resources.configuration.smallestScreenWidthDp >= 600) "tab" else "phone"

    /** Endereço para o atalho do iPhone. */
    fun iphoneUrl() = "http://${localIp().substringBefore(" ")}:$HTTP_PORT/release?k=$group"

    private val verifier = Group.Verifier()
    private val warned = java.util.Collections.synchronizedSet(mutableSetOf<String>())

    private fun notePeer(name: String, kind: String) {
        peers[name] = Peer(kind, System.currentTimeMillis())
    }

    private val io = Executors.newSingleThreadExecutor()
    private val profiles = mutableMapOf<Int, BluetoothProfile>()
    @Volatile private var lastClaimAt = 0L
    @Volatile var cooldownUntil = 0L
    @Volatile private var running = true
    private var socket: DatagramSocket? = null
    private var server: java.net.ServerSocket? = null
    private var multicastLock: WifiManager.MulticastLock? = null
    private var scanner: PodsScanner? = null

    private fun adapter() = ctx.getSystemService(BluetoothManager::class.java).adapter

    fun start() {
        instance = this
        val listener = object : BluetoothProfile.ServiceListener {
            override fun onServiceConnected(profile: Int, proxy: BluetoothProfile) {
                profiles[profile] = proxy
            }
            override fun onServiceDisconnected(profile: Int) {
                profiles.remove(profile)
            }
        }
        adapter().getProfileProxy(ctx, listener, BluetoothProfile.A2DP)
        adapter().getProfileProxy(ctx, listener, BluetoothProfile.HEADSET)

        // Wi-Fi descarta broadcasts com a tela apagada sem este lock
        multicastLock = ctx.getSystemService(WifiManager::class.java)
            .createMulticastLock("airswitch").apply { setReferenceCounted(false); acquire() }

        ensureScanner()
        Thread(::udpLoop, "airswitch-udp").start()
        Thread(::httpLoop, "airswitch-http").start()
        Thread({
            while (running) {
                broadcast("HELLO $kind $me")
                try { Thread.sleep(10_000) } catch (_: InterruptedException) {}
            }
        }, "airswitch-hello").start()
        if (!Group.selfTest()) AgentLog.add("ERRO: assinatura incompatível com a versão para Windows")
        AgentLog.add("serviço iniciado (UDP $UDP_PORT) — código do grupo ${Group.pretty(group)}")
        AgentLog.add("endereço para o iPhone: ${iphoneUrl()}")
    }

    /** Liga a leitura de bateria por BLE (se a permissão já foi dada). */
    fun ensureScanner() {
        if (scanner != null) return
        if (ctx.checkSelfPermission(android.Manifest.permission.BLUETOOTH_SCAN) !=
            android.content.pm.PackageManager.PERMISSION_GRANTED) return
        scanner = PodsScanner(ctx) { st, appeared ->
            if (appeared && noticeCase) Balloon.show(ctx, ctx.getString(R.string.airpods_nearby), st)
        }.also { it.start() }
    }

    fun stop() {
        scanner?.stop()
        scanner = null
        running = false
        socket?.close()
        server?.close()
        multicastLock?.release()
        instance = null
    }

    // ------------------------------------------------------------ Bluetooth

    private fun airpods(): BluetoothDevice? =
        headset.let { h -> adapter().bondedDevices.firstOrNull { it.name?.contains(h, ignoreCase = true) == true } }

    fun isConnected(): Boolean {
        val dev = airpods() ?: return false
        val a2dp = profiles[BluetoothProfile.A2DP] ?: return false
        return a2dp.getConnectionState(dev) == BluetoothProfile.STATE_CONNECTED
    }

    private fun call(profile: Int, method: String): Boolean {
        val dev = airpods() ?: return false
        val proxy = profiles[profile] ?: return false
        val cls = if (profile == BluetoothProfile.A2DP) BluetoothA2dp::class.java else BluetoothHeadset::class.java
        return try {
            cls.getDeclaredMethod(method, BluetoothDevice::class.java)
                .apply { isAccessible = true }
                .invoke(proxy, dev) as? Boolean ?: false
        } catch (e: Throwable) {
            false // viva-voz exige permissão de sistema; o Android liga ele sozinho
        }
    }

    fun connect() = call(BluetoothProfile.A2DP, "connect")

    /** "Puxar para cá" manual: avisa a rede e conecta. */
    fun manualClaim() {
        lastClaimAt = System.currentTimeMillis()
        broadcast("CLAIM $me")
        connect()
        lastEvent = ctx.getString(R.string.ev_manual) to System.currentTimeMillis()
    }

    fun manualRelease() = Thread { releaseNow(ctx.getString(R.string.manual_disconnect)) }.start()

    fun disconnect() {
        call(BluetoothProfile.A2DP, "disconnect")
        call(BluetoothProfile.HEADSET, "disconnect")
    }

    // ----------------------------------------------------------------- rede

    private fun broadcast(msg: String) {
        io.execute {
            try {
                DatagramSocket().use { s ->
                    s.broadcast = true
                    val data = Group.sign(group, msg).toByteArray()
                    s.send(DatagramPacket(data, data.size, InetAddress.getByName("255.255.255.255"), UDP_PORT))
                }
            } catch (e: Exception) {
                AgentLog.add("falha ao enviar broadcast: ${e.message}")
            }
        }
    }

    /** IPs IPv4 do aparelho (Wi-Fi e Tailscale). */
    fun localIp(): String = try {
        java.net.NetworkInterface.getNetworkInterfaces().toList()
            .filter { it.isUp && !it.isLoopback }
            .flatMap { it.inetAddresses.toList() }
            .filterIsInstance<java.net.Inet4Address>()
            .mapNotNull { it.hostAddress }
            .joinToString(" / ")
            .ifEmpty { "?" }
    } catch (e: Exception) { "?" }

    /** Solta o fone (pausando a mídia antes). */
    private fun releaseNow(who: String) {
        if (!isConnected()) return
        val t = System.currentTimeMillis()
        val paused = pauseAll()
        if (paused > 0) AgentLog.add("reprodução pausada em $paused app(s)")
        disconnect()
        broadcast("RELEASED $me")
        lastEvent = ctx.getString(R.string.ev_moved, who) to System.currentTimeMillis()
        AgentLog.add("fone desconectado ($who) em ${System.currentTimeMillis() - t} ms")
    }

    /** HTTP mínimo para o Atalhos do iPhone: GET /release, GET /status. */
    private fun httpLoop() {
        try {
            val srv = java.net.ServerSocket().apply {
                reuseAddress = true
                bind(InetSocketAddress(HTTP_PORT))
            }
            server = srv
            while (running) {
                val c = try { srv.accept() } catch (e: Exception) { if (running) continue else break }
                // cada conexão isolada: um cliente que não manda nada não derruba o servidor
                Thread {
                    try {
                        c.use { handleHttp(it) }
                    } catch (e: Exception) {
                        // ignora clientes com erro/timeout
                    }
                }.start()
            }
        } catch (e: Exception) {
            if (running) AgentLog.add("servidor HTTP interrompido: ${e.message}")
        }
    }

    private fun handleHttp(c: java.net.Socket) {
        c.soTimeout = 3000
        val line = c.getInputStream().bufferedReader().readLine() ?: return
        val path = line.split(" ").getOrNull(1) ?: "/"
        val allowed = Group.urlOk(group, path)
        if (!allowed && path != "/") AgentLog.add("pedido HTTP recusado (${c.inetAddress?.hostAddress}): código do grupo ausente ou errado")
        val body = when {
            !allowed -> "EarHop: codigo do grupo ausente ou errado. Use /release?k=<codigo>"
            path.startsWith("/release") -> {
                broadcast("CLAIM iphone")
                notePeer("iPhone", "phone")
                releaseNow("iPhone")
                "ok"
            }
            path.startsWith("/status") -> "$me: fone ${if (isConnected()) "aqui" else "fora"}"
            else -> "airswitch: use /release ou /status"
        }
        val bytes = body.toByteArray()
        c.getOutputStream().write(
            ("HTTP/1.1 ${if (allowed) "200 OK" else "403 Forbidden"}\r\nContent-Type: text/plain; charset=utf-8\r\n" +
                "Content-Length: ${bytes.size}\r\nConnection: close\r\n\r\n").toByteArray() + bytes
        )
        c.getOutputStream().flush()
    }

    private fun udpLoop() {
        try {
            val s = DatagramSocket(null).apply {
                reuseAddress = true
                broadcast = true
                bind(InetSocketAddress(UDP_PORT))
            }
            socket = s
            val buf = ByteArray(512)
            while (running) {
                val p = DatagramPacket(buf, buf.size)
                s.receive(p)
                val raw = String(p.data, 0, p.length).trim()
                val from = p.address?.hostAddress ?: "?"
                val msg = when (val r = verifier.check(group, raw)) {
                    is Group.Result.Ok -> r.payload
                    is Group.Result.Repeated -> continue
                    else -> {
                        val text = when (r) {
                            is Group.Result.Format -> "dispositivo com versão anterior do EarHop (sem código do grupo)"
                            is Group.Result.WrongGroup -> "mensagem de outro grupo (código diferente)"
                            is Group.Result.Clock -> "diferença de ${r.diff} s no relógio; verifique a data e a hora dos dispositivos"
                            else -> ""
                        }
                        if (warned.add("$from ${r.javaClass.simpleName}")) AgentLog.add("mensagem de $from ignorada: $text")
                        continue
                    }
                }
                val parts = msg.split(" ", limit = 2)
                val cmd = parts[0]
                val rest = parts.getOrNull(1)?.trim() ?: ""
                when {
                    cmd == "HELLO" -> {
                        val hp = rest.split(" ", limit = 2)
                        val kind = hp[0]
                        val name = hp.getOrNull(1)?.trim() ?: ""
                        if (name.isNotEmpty() && name != me) notePeer(name, kind)
                    }
                    cmd == "RELEASED" && rest != me -> lastReleasedBy = rest to System.currentTimeMillis()
                    cmd == "CLAIM" && rest.isNotEmpty() && rest != me -> {
                        if (rest.equals("iphone", ignoreCase = true)) notePeer("iPhone", "phone")
                        if (System.currentTimeMillis() - lastClaimAt < 1500) {
                            AgentLog.add("pedido de $rest ignorado: o fone acabou de ser conectado a este dispositivo")
                        } else {
                            releaseNow(rest)
                        }
                    }
                }
            }
        } catch (e: Exception) {
            if (running) AgentLog.add("comunicação UDP interrompida: ${e.message}")
        }
    }

    // ---------------------------------------------------------------- mídia

    /** Um app começou a tocar: pausa, avisa, conecta, retoma. */
    /** Um app com controle de mídia (YouTube, Spotify…) começou a tocar. */
    fun onPlaybackStarted(controller: MediaController) {
        claimFor(controller.packageName, { controller.transportControls.pause() }, { controller.transportControls.play() })
    }

    /**
     * Começou a tocar áudio de um app que não publica controle de mídia (ex.: áudio do WhatsApp).
     * Não dá para pausar esse app, então o som fica mudo durante a troca.
     */
    fun onAudioStarted() {
        val am = ctx.getSystemService(android.media.AudioManager::class.java)
        claimFor(
            ctx.getString(R.string.app_without_media_controls),
            { am.adjustStreamVolume(android.media.AudioManager.STREAM_MUSIC, android.media.AudioManager.ADJUST_MUTE, 0) },
            { am.adjustStreamVolume(android.media.AudioManager.STREAM_MUSIC, android.media.AudioManager.ADJUST_UNMUTE, 0) },
        )
    }

    private fun claimFor(app: String, hold: () -> Unit, resume: () -> Unit) {
        if (System.currentTimeMillis() < cooldownUntil) return // nosso próprio "retomar"
        if (isConnected()) return
        if (!auto) return
        AgentLog.add("reprodução iniciada em $app")
        val t0 = System.currentTimeMillis()
        lastClaimAt = t0
        cooldownUntil = t0 + 30_000 // bloqueia novos disparos durante a troca

        runCatching(hold)
        broadcast("CLAIM $me")
        connect()

        Thread {
            var ok = false
            while (System.currentTimeMillis() - t0 < 20_000) {
                if (isConnected()) { ok = true; break }
                Thread.sleep(100)
            }
            Thread.sleep(300) // Android troca a saída de áudio
            runCatching(resume)
            cooldownUntil = System.currentTimeMillis() + 2000
            AgentLog.add(
                if (ok) "fone conectado em ${System.currentTimeMillis() - t0} ms ($app)"
                else "o fone não conectou em 20 s; a reprodução foi retomada"
            )
            if (ok) {
                val took = (System.currentTimeMillis() - t0) / 1000.0
                val src = lastReleasedBy?.takeIf { System.currentTimeMillis() - it.second < 25_000 }?.first
                lastEvent = (if (src != null) ctx.getString(R.string.ev_received, src, took) else ctx.getString(R.string.ev_connected, took)) to System.currentTimeMillis()
                if (noticeConnect) Balloon.show(ctx, ctx.getString(R.string.balloon_connected), PodsState.fresh())
            }
        }.start()
    }
}
