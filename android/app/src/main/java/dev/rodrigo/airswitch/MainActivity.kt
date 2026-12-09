package dev.rodrigo.airswitch

import android.Manifest
import android.app.Activity
import android.content.ComponentName
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.provider.Settings
import android.view.WindowInsets
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

/** Tela do AirSwitch: status, liberação de permissões e log do agente. */
class MainActivity : Activity() {

    private lateinit var statusView: TextView
    private lateinit var logView: TextView
    private val handler = Handler(Looper.getMainLooper())
    private val refresh = object : Runnable {
        override fun run() {
            update()
            handler.postDelayed(this, 1000)
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        statusView = TextView(this).apply { textSize = 16f; setPadding(0, 0, 0, 24) }
        logView = TextView(this).apply { textSize = 13f; setPadding(0, 24, 0, 0) }

        fun button(label: String, action: () -> Unit) = Button(this).apply {
            text = label
            setOnClickListener { action() }
        }

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            addView(TextView(context).apply { text = "AirSwitch"; textSize = 22f; setPadding(0, 0, 0, 16) })
            addView(statusView)
            addView(button("1. Liberar acesso a notificações") {
                startActivity(Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS))
            })
            addView(button("2. Não restringir bateria") { askBattery() })
            addView(button("Puxar fone agora") {
                Agent.instance?.let { Thread { it.connect() }.start() } ?: AgentLog.add("agente não está ativo")
            })
            addView(button("Soltar fone") {
                Agent.instance?.let { Thread { it.disconnect() }.start() } ?: AgentLog.add("agente não está ativo")
            })
            addView(ScrollView(context).apply { addView(logView) })
        }
        root.setOnApplyWindowInsetsListener { v, insets ->
            val bars = insets.getInsets(WindowInsets.Type.systemBars())
            v.setPadding(32 + bars.left, 32 + bars.top, 32 + bars.right, 32 + bars.bottom)
            insets
        }
        setContentView(root)

        if (checkSelfPermission(Manifest.permission.BLUETOOTH_CONNECT) != PackageManager.PERMISSION_GRANTED) {
            requestPermissions(arrayOf(Manifest.permission.BLUETOOTH_CONNECT), 1)
        }
    }

    override fun onResume() {
        super.onResume()
        handler.post(refresh)
    }

    override fun onPause() {
        super.onPause()
        handler.removeCallbacks(refresh)
    }

    private fun listenerEnabled(): Boolean {
        val flat = Settings.Secure.getString(contentResolver, "enabled_notification_listeners") ?: return false
        val me = ComponentName(this, MediaWatcher::class.java).flattenToString()
        return flat.split(":").any { it == me }
    }

    private fun batteryFree(): Boolean =
        getSystemService(PowerManager::class.java).isIgnoringBatteryOptimizations(packageName)

    @android.annotation.SuppressLint("BatteryLife")
    private fun askBattery() {
        startActivity(
            Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, Uri.parse("package:$packageName"))
        )
    }

    private fun update() {
        val agent = Agent.instance
        statusView.text = buildString {
            appendLine("Acesso a notificações: ${if (listenerEnabled()) "OK" else "FALTA (passo 1)"}")
            appendLine("Bateria sem restrição: ${if (batteryFree()) "OK" else "FALTA (passo 2)"}")
            appendLine("Agente: ${if (agent != null) "ativo" else "parado"}")
            append("Fone: ${if (agent?.isConnected() == true) "aqui" else "fora"}")
        }
        logView.text = AgentLog.text()
    }
}
