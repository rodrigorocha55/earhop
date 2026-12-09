package dev.rodrigo.airswitch

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.bluetooth.BluetoothA2dp
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothHeadset
import android.bluetooth.BluetoothManager
import android.bluetooth.BluetoothProfile
import android.content.pm.PackageManager
import android.os.Bundle
import android.view.WindowInsets
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

/**
 * Protótipo de viabilidade: o Tab consegue puxar/soltar o AirPods sozinho?
 * Usa os métodos ocultos connect()/disconnect() dos perfis A2DP (música) e
 * HEADSET (viva-voz), chamados por reflexão — mesma técnica do CAPod
 * (github.com/d4rken-org/capod): no AOSP, A2dp.connect só exige
 * BLUETOOTH_CONNECT; Headset.connect exige MODIFY_PHONE_STATE (deve falhar),
 * mas o Android conecta o viva-voz sozinho depois que o A2DP conecta.
 */
@SuppressLint("MissingPermission")
class MainActivity : Activity() {

    private val profiles = mutableMapOf<Int, BluetoothProfile>()
    private lateinit var logView: TextView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        logView = TextView(this).apply { textSize = 14f; setPadding(32, 32, 32, 32) }
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            addView(TextView(context).apply { text = "AirSwitch"; textSize = 22f; setPadding(0, 0, 0, 24) })
            addView(Button(context).apply { text = "Conectar AirPods"; setOnClickListener { act(true) } })
            addView(Button(context).apply { text = "Desconectar AirPods"; setOnClickListener { act(false) } })
            addView(Button(context).apply { text = "Status"; setOnClickListener { status() } })
            addView(ScrollView(context).apply { addView(logView) })
        }
        // Android 15 desenha o app atrás das barras do sistema (edge-to-edge):
        // aplica as margens das barras para os botões não ficarem escondidos.
        root.setOnApplyWindowInsetsListener { v, insets ->
            val bars = insets.getInsets(WindowInsets.Type.systemBars())
            v.setPadding(32 + bars.left, 32 + bars.top, 32 + bars.right, 32 + bars.bottom)
            insets
        }
        setContentView(root)

        if (checkSelfPermission(Manifest.permission.BLUETOOTH_CONNECT) != PackageManager.PERMISSION_GRANTED) {
            requestPermissions(arrayOf(Manifest.permission.BLUETOOTH_CONNECT), 1)
        } else {
            initProfiles()
        }
    }

    override fun onRequestPermissionsResult(code: Int, perms: Array<out String>, results: IntArray) {
        if (results.firstOrNull() == PackageManager.PERMISSION_GRANTED) initProfiles()
        else log("Sem permissão de Bluetooth — o app não funciona sem ela.")
    }

    private fun adapter() = getSystemService(BluetoothManager::class.java).adapter

    private fun initProfiles() {
        val listener = object : BluetoothProfile.ServiceListener {
            override fun onServiceConnected(profile: Int, proxy: BluetoothProfile) {
                profiles[profile] = proxy
                log("Perfil pronto: ${name(profile)}")
            }
            override fun onServiceDisconnected(profile: Int) {
                profiles.remove(profile)
            }
        }
        adapter().getProfileProxy(this, listener, BluetoothProfile.A2DP)
        adapter().getProfileProxy(this, listener, BluetoothProfile.HEADSET)
    }

    private fun airpods(): BluetoothDevice? =
        adapter().bondedDevices.firstOrNull { it.name?.contains("AirPods", ignoreCase = true) == true }

    private fun act(connect: Boolean) {
        val dev = airpods() ?: return log("AirPods não está pareado com o Tab.")
        val method = if (connect) "connect" else "disconnect"
        // A2DP primeiro (é o que funciona sem privilégios); HEADSET é tentativa extra.
        val order = if (connect) listOf(BluetoothProfile.A2DP, BluetoothProfile.HEADSET)
                    else listOf(BluetoothProfile.A2DP, BluetoothProfile.HEADSET)
        for (p in order) {
            val proxy = profiles[p]
            if (proxy == null) {
                log("${name(p)}: perfil ainda não carregou")
                continue
            }
            try {
                val cls = if (p == BluetoothProfile.A2DP) BluetoothA2dp::class.java else BluetoothHeadset::class.java
                val m = cls.getDeclaredMethod(method, BluetoothDevice::class.java).apply { isAccessible = true }
                val ok = m.invoke(proxy, dev)
                log("${name(p)} $method → $ok")
            } catch (e: Throwable) {
                val cause = (e.cause ?: e)
                log("${name(p)} $method FALHOU: ${cause.javaClass.simpleName}: ${cause.message}")
            }
        }
    }

    private fun status() {
        val dev = airpods() ?: return log("AirPods não está pareado com o Tab.")
        for ((p, proxy) in profiles) {
            val s = when (proxy.getConnectionState(dev)) {
                BluetoothProfile.STATE_CONNECTED -> "conectado"
                BluetoothProfile.STATE_CONNECTING -> "conectando"
                BluetoothProfile.STATE_DISCONNECTING -> "desconectando"
                else -> "desconectado"
            }
            log("${name(p)}: $s")
        }
    }

    private fun name(p: Int) = when (p) {
        BluetoothProfile.A2DP -> "Música (A2DP)"
        BluetoothProfile.HEADSET -> "Viva-voz (HFP)"
        else -> "Perfil $p"
    }

    private fun log(msg: String) = runOnUiThread { logView.append("$msg\n") }
}
