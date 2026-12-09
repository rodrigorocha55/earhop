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
        const val ME = "TAB"
        var instance: Agent? = null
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
        AgentLog.add("agente ativo (UDP $UDP_PORT) — iPhone: http://${localIp()}:$HTTP_PORT/release")
    }

    /** Liga a leitura de bateria por BLE (se a permissão já foi dada). */
    fun ensureScanner() {
        if (scanner != null) return
        if (ctx.checkSelfPermission(android.Manifest.permission.BLUETOOTH_SCAN) !=
            android.content.pm.PackageManager.PERMISSION_GRANTED) return
        scanner = PodsScanner(ctx) { st, appeared ->
            if (appeared) Balloon.show(ctx, "AirPods por perto", st)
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
        adapter().bondedDevices.firstOrNull { it.name?.contains("AirPods", ignoreCase = true) == true }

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
                    val data = msg.toByteArray()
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
        if (paused > 0) AgentLog.add("pausei $paused app(s)")
        disconnect()
        AgentLog.add("soltei o fone ($who) em ${System.currentTimeMillis() - t} ms")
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
            if (running) AgentLog.add("HTTP parou: ${e.message}")
        }
    }

    private fun handleHttp(c: java.net.Socket) {
        c.soTimeout = 3000
        val line = c.getInputStream().bufferedReader().readLine() ?: return
        val path = line.split(" ").getOrNull(1) ?: "/"
        val body = when {
            path.startsWith("/release") -> {
                broadcast("CLAIM iphone")
                releaseNow("iPhone via HTTP")
                "ok"
            }
            path.startsWith("/status") -> "TAB: fone ${if (isConnected()) "aqui" else "fora"}"
            else -> "airswitch: use /release ou /status"
        }
        val bytes = body.toByteArray()
        c.getOutputStream().write(
            ("HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\n" +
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
                val msg = String(p.data, 0, p.length).trim()
                val parts = msg.split(" ", limit = 2)
                if (parts[0] == "CLAIM" && parts.getOrNull(1) != ME) {
                    val who = parts.getOrNull(1) ?: "?"
                    if (System.currentTimeMillis() - lastClaimAt < 1500) {
                        AgentLog.add("ignorei CLAIM de $who: acabei de pegar o fone")
                        continue
                    }
                    releaseNow(who)
                }
            }
        } catch (e: Exception) {
            if (running) AgentLog.add("UDP parou: ${e.message}")
        }
    }

    // ---------------------------------------------------------------- mídia

    /** Um app começou a tocar: pausa, avisa, conecta, retoma. */
    fun onPlaybackStarted(controller: MediaController) {
        if (System.currentTimeMillis() < cooldownUntil) return // nosso próprio "retomar"
        if (isConnected()) return
        val app = controller.packageName
        AgentLog.add("play detectado em $app")
        val t0 = System.currentTimeMillis()
        lastClaimAt = t0
        cooldownUntil = t0 + 30_000 // bloqueia novos disparos durante a troca

        controller.transportControls.pause()
        broadcast("CLAIM $ME")
        connect()

        Thread {
            var ok = false
            while (System.currentTimeMillis() - t0 < 20_000) {
                if (isConnected()) { ok = true; break }
                Thread.sleep(100)
            }
            Thread.sleep(300) // Android troca a saída de áudio
            controller.transportControls.play()
            cooldownUntil = System.currentTimeMillis() + 2000
            AgentLog.add(
                if (ok) "FONE AQUI em ${System.currentTimeMillis() - t0} ms ($app)"
                else "não conectou em 20 s — retomando assim mesmo"
            )
            if (ok) Balloon.show(ctx, "Fone conectado ao Tab", PodsState.fresh())
        }.start()
    }
}
