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
 *  [6]=bateria dos fones (nibbles), [7]=flags de carga (nibble alto) + bateria do estojo (nibble baixo)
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

/** Último estado conhecido (compartilhado com a tela). */
object PodsState {
    @Volatile var last: PodsStatus? = null
    fun fresh(): PodsStatus? = last?.takeIf { System.currentTimeMillis() - it.at < 30_000 }
}

/**
 * Escuta os anúncios BLE da Apple. Só considera sinais fortes (o fone está perto)
 * para não confundir com o AirPods de outra pessoa.
 */
@SuppressLint("MissingPermission")
class PodsScanner(private val ctx: Context, private val onStatus: (PodsStatus, Boolean) -> Unit) {
    private var cb: ScanCallback? = null
    private var lastStrongAt = 0L

    fun start() {
        val scanner = ctx.getSystemService(BluetoothManager::class.java).adapter?.bluetoothLeScanner ?: return
        val filter = ScanFilter.Builder()
            .setManufacturerData(0x004C, byteArrayOf(0x07), byteArrayOf(0xFF.toByte()))
            .build()
        val settings = ScanSettings.Builder().setScanMode(ScanSettings.SCAN_MODE_LOW_POWER).build()
        cb = object : ScanCallback() {
            override fun onScanResult(type: Int, r: ScanResult) {
                val data = r.scanRecord?.getManufacturerSpecificData(0x004C) ?: return
                if (r.rssi < -70) return // longe demais
                val st = ProximityParser.parse(data, r.rssi) ?: return
                val now = System.currentTimeMillis()
                // "apareceu agora" = sinal forte depois de 30 s sem ver o fone (ex.: abriu o estojo)
                val appeared = now - lastStrongAt > 30_000 && r.rssi > -60
                if (r.rssi > -60) lastStrongAt = now
                PodsState.last = st
                onStatus(st, appeared)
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
