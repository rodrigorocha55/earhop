package dev.rodrigo.airswitch

import android.annotation.SuppressLint
import android.bluetooth.BluetoothManager
import android.bluetooth.le.ScanCallback
import android.bluetooth.le.ScanFilter
import android.bluetooth.le.ScanResult
import android.bluetooth.le.ScanSettings
import android.content.Context

/** Estado do fone lido do anúncio BLE ("proximity pairing") da Apple. */
data class PodsStatus(
    val left: Int?,          // % (passos de 10) ou null se desconhecido
    val right: Int?,
    val case: Int?,
    val chargingLeft: Boolean,
    val chargingRight: Boolean,
    val chargingCase: Boolean,
    val inEarLeft: Boolean,
    val inEarRight: Boolean,
    val model: Int,
    val rssi: Int,
    val at: Long = System.currentTimeMillis(),
)

/**
 * Leitor do anúncio BLE da Apple (fabricante 0x004C, tipo 0x07), escrito a partir
 * da documentação pública do formato:
 *  [0]=0x07 tipo, [1]=tamanho, [2]=prefixo, [3..4]=modelo, [5]=estado,
 *  [6]=bateria dos fones (nibbles), [7]=flags de carga (nibble alto) + bateria do estojo (nibble baixo),
 *  [8]=contador de abertura da tampa (muda quando o estojo é aberto)
 */
object ProximityParser {
    fun parse(d: ByteArray, rssi: Int): PodsStatus? {
        if (d.size < 9 || d[0].toInt() != 0x07) return null
        val u = { i: Int -> d[i].toInt() and 0xFF }
        val model = (u(4) shl 8) or u(3)
        val status = u(5)
        val flip = (status and 0x20) == 0 // qual fone está "falando"
        val hi = u(6) shr 4
        val lo = u(6) and 0x0F
        val pct = { v: Int -> if (v in 0..10) v * 10 else null }
        val chargeFlags = u(7) shr 4
        return PodsStatus(
            left = pct(if (flip) hi else lo),
            right = pct(if (flip) lo else hi),
            case = pct(u(7) and 0x0F),
            chargingLeft = (chargeFlags and (if (flip) 0b10 else 0b01)) != 0,
            chargingRight = (chargeFlags and (if (flip) 0b01 else 0b10)) != 0,
            chargingCase = (chargeFlags and 0b100) != 0,
            inEarLeft = (status and (if (flip) 0x08 else 0x02)) != 0,
            inEarRight = (status and (if (flip) 0x02 else 0x08)) != 0,
            model = model,
            rssi = rssi,
        )
    }
}

/**
 * Estabiliza as leituras: o AirPods alterna qual fone transmite e às vezes manda valores
 * desconhecidos; mostra a moda das últimas leituras, só do aparelho com sinal mais forte.
 */
class Stabilizer {
    private var locked: Triple<String, Int, Long>? = null
    private val hist = List(3) { ArrayDeque<Int>() }
    private val flags = List(3) { ArrayDeque<Boolean>() }
    private var shown: PodsStatus? = null

    private fun mode(h: ArrayDeque<Int>): Int? = h.groupingBy { it }.eachCount().maxByOrNull { it.value }?.key
    private fun majority(h: ArrayDeque<Boolean>) = h.count { it } * 2 > h.size

    /** Devolve o novo estado só quando o que se mostra mudou. */
    @Synchronized
    fun feed(addr: String, st: PodsStatus): PodsStatus? {
        val now = System.currentTimeMillis()
        val l = locked
        if (l != null && l.first != addr) {
            if (now - l.third < 20_000 && st.rssi < l.second + 10) return null
            hist.forEach { it.clear() }; flags.forEach { it.clear() }
        } else if (l != null && now - l.third > 15_000) {
            // estojo ficou fechado: começa do zero para o valor novo aparecer na hora
            hist.forEach { it.clear() }; flags.forEach { it.clear() }
        }
        locked = Triple(addr, st.rssi, now)
        listOf(st.left, st.right, st.case).forEachIndexed { i, v ->
            if (v != null) { hist[i].addLast(v); if (hist[i].size > 7) hist[i].removeFirst() }
        }
        listOf(st.chargingLeft, st.chargingRight, st.chargingCase).forEachIndexed { i, f ->
            flags[i].addLast(f); if (flags[i].size > 7) flags[i].removeFirst()
        }
        val out = st.copy(
            left = mode(hist[0]), right = mode(hist[1]), case = mode(hist[2]),
            chargingLeft = majority(flags[0]), chargingRight = majority(flags[1]), chargingCase = majority(flags[2]),
        )
        PodsState.last = out
        val old = shown
        shown = out
        val same = old != null && old.left == out.left && old.right == out.right && old.case == out.case &&
            old.chargingLeft == out.chargingLeft && old.chargingRight == out.chargingRight && old.chargingCase == out.chargingCase
        return if (same) null else out
    }
}

/** Último estado conhecido (compartilhado com a tela). */
object PodsState {
    @Volatile var last: PodsStatus? = null
    fun fresh(): PodsStatus? = last?.takeIf { System.currentTimeMillis() - it.at < 600_000 } // última leitura confiável (até 10 min)
}

/**
 * Escuta os anúncios BLE da Apple. Só considera sinais fortes (o fone está perto)
 * para não confundir com o AirPods de outra pessoa.
 */
@SuppressLint("MissingPermission")
class PodsScanner(private val ctx: Context, private val onStatus: (PodsStatus, Boolean) -> Unit) {
    private var cb: ScanCallback? = null
    private var lastStrongAt = 0L
    private var lastLid: Int? = null
    private var lastNotice = 0L
    private var lastOpenAt = 0L
    private val stab = Stabilizer()

    fun start() {
        val scanner = ctx.getSystemService(BluetoothManager::class.java).adapter?.bluetoothLeScanner ?: return
        val filter = ScanFilter.Builder()
            .setManufacturerData(0x004C, byteArrayOf(0x07), byteArrayOf(0xFF.toByte()))
            .build()
        val settings = ScanSettings.Builder().setScanMode(ScanSettings.SCAN_MODE_BALANCED).build()
        cb = object : ScanCallback() {
            override fun onScanResult(type: Int, r: ScanResult) {
                val data = r.scanRecord?.getManufacturerSpecificData(0x004C) ?: return
                if (r.rssi < -70) return // longe demais
                val st = ProximityParser.parse(data, r.rssi) ?: return
                val now = System.currentTimeMillis()
                if (r.rssi > -60) lastStrongAt = now
                // aviso só quando a tampa do estojo é aberta (byte 8 muda), não a cada anúncio do estojo fechado
                val lid = data[8].toInt() and 0xFF
                var appeared = false
                if (r.rssi > -60) {
                    val changed = lastLid == null || lastLid != lid
                    lastLid = lid
                    if (changed) lastOpenAt = now
                    if (changed && now - lastNotice > 60_000) { appeared = true; lastNotice = now }
                }
                // com o estojo fechado o anúncio traz bateria errada: só confia logo após abrir a tampa (45 s)
                // ou com algum fone no ouvido
                val trusted = st.inEarLeft || st.inEarRight || now - lastOpenAt < 45_000
                if (!trusted) return
                val shown = stab.feed(r.device.address, st)
                if (shown != null || appeared) onStatus(shown ?: PodsState.last ?: st, appeared)
            }
        }
        try {
            scanner.startScan(listOf(filter), settings, cb)
            AgentLog.add("leitura de bateria (BLE) ativa")
        } catch (e: Exception) {
            AgentLog.add("BLE indisponível: ${e.message}")
        }
    }

    fun stop() {
        try {
            cb?.let { ctx.getSystemService(BluetoothManager::class.java).adapter?.bluetoothLeScanner?.stopScan(it) }
        } catch (_: Exception) {}
    }
}
