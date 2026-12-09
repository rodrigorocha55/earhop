package dev.rodrigo.airswitch

import android.Manifest
import android.app.Activity
import android.content.ComponentName
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.provider.Settings
import android.view.Gravity
import android.view.View
import android.view.WindowInsets
import android.widget.Button
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

/** Tela do AirSwitch: estado do fone, bateria, configuração e log. */
class MainActivity : Activity() {

    private val bg = Color.parseColor("#0B1220")
    private val cardBg = Color.parseColor("#15203A")
    private val accent = Color.parseColor("#7DD3FC")
    private val muted = Color.parseColor("#94A3B8")

    private lateinit var where: TextView
    private lateinit var pods: PodsView
    private lateinit var podsHint: TextView
    private lateinit var setupCard: LinearLayout
    private lateinit var setupList: LinearLayout
    private lateinit var logView: TextView
    private var logOpen = false

    private val handler = Handler(Looper.getMainLooper())
    private val refresh = object : Runnable {
        override fun run() { update(); handler.postDelayed(this, 1000) }
    }

    private val d get() = resources.displayMetrics.density
    private fun dp(v: Int) = (v * d).toInt()

    private fun card() = LinearLayout(this).apply {
        orientation = LinearLayout.VERTICAL
        setPadding(dp(18), dp(16), dp(18), dp(16))
        background = GradientDrawable().apply { setColor(cardBg); cornerRadius = 24 * d }
        layoutParams = LinearLayout.LayoutParams(-1, -2).apply { bottomMargin = dp(14) }
    }

    private fun title(t: String) = TextView(this).apply {
        text = t; setTextColor(muted); textSize = 13f; letterSpacing = 0.08f
        setPadding(0, 0, 0, dp(8))
    }

    private fun pill(label: String, primary: Boolean = false, action: () -> Unit) = Button(this).apply {
        text = label
        isAllCaps = false
        textSize = 15f
        setTextColor(if (primary) Color.parseColor("#0B1220") else Color.WHITE)
        background = GradientDrawable().apply {
            setColor(if (primary) accent else Color.parseColor("#22304F")); cornerRadius = 40 * d
        }
        layoutParams = LinearLayout.LayoutParams(0, dp(48), 1f).apply { marginEnd = dp(6); marginStart = dp(6) }
        setOnClickListener { action() }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.decorView.setBackgroundColor(bg)

        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }

        // cabeçalho
        root.addView(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(0, 0, 0, dp(18))
            addView(ImageView(context).apply {
                setImageResource(R.mipmap.ic_launcher)
                layoutParams = LinearLayout.LayoutParams(dp(44), dp(44)).apply { marginEnd = dp(12) }
            })
            addView(TextView(context).apply { text = "AirSwitch"; textSize = 24f; setTextColor(Color.WHITE); paint.isFakeBoldText = true })
        })

        // estado + bateria
        root.addView(card().apply {
            addView(title("SEU FONE"))
            where = TextView(context).apply { textSize = 20f; setTextColor(Color.WHITE); paint.isFakeBoldText = true }
            addView(where)
            pods = PodsView(context)
            addView(pods)
            podsHint = TextView(context).apply { textSize = 12f; setTextColor(muted); gravity = Gravity.CENTER }
            addView(podsHint)
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.HORIZONTAL
                setPadding(0, dp(12), 0, 0)
                addView(pill("Puxar para o Tab", primary = true) {
                    Agent.instance?.let { Thread { it.connect() }.start() }
                })
                addView(pill("Soltar") {
                    Agent.instance?.let { Thread { it.disconnect() }.start() }
                })
            })
        })

        // configuração (some quando tudo estiver ok)
        setupCard = card().apply {
            addView(title("CONFIGURAÇÃO"))
            setupList = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
            addView(setupList)
        }
        root.addView(setupCard)

        // log recolhível
        root.addView(card().apply {
            addView(TextView(context).apply {
                text = "Registro de atividade  ▾"; setTextColor(muted); textSize = 13f
                setOnClickListener { logOpen = !logOpen; logView.visibility = if (logOpen) View.VISIBLE else View.GONE }
            })
            logView = TextView(context).apply {
                textSize = 12f; setTextColor(Color.parseColor("#CBD5E1")); visibility = View.GONE
                setPadding(0, dp(10), 0, 0); typeface = android.graphics.Typeface.MONOSPACE
            }
            addView(logView)
        })

        val scroll = ScrollView(this).apply { addView(root) }
        scroll.setOnApplyWindowInsetsListener { v, insets ->
            val b = insets.getInsets(WindowInsets.Type.systemBars())
            v.setPadding(dp(18) + b.left, dp(18) + b.top, dp(18) + b.right, dp(18) + b.bottom)
            insets
        }
        setContentView(scroll)
    }

    override fun onResume() {
        super.onResume()
        val need = listOf(Manifest.permission.BLUETOOTH_CONNECT, Manifest.permission.BLUETOOTH_SCAN)
            .filter { checkSelfPermission(it) != PackageManager.PERMISSION_GRANTED }
        if (need.isNotEmpty()) requestPermissions(need.toTypedArray(), 1)
        Agent.instance?.ensureScanner()
        handler.post(refresh)
    }

    override fun onRequestPermissionsResult(code: Int, perms: Array<out String>, results: IntArray) {
        Agent.instance?.ensureScanner()
    }

    override fun onPause() {
        super.onPause()
        handler.removeCallbacks(refresh)
    }

    // ------------------------------------------------------------ estado

    private fun listenerEnabled(): Boolean {
        val flat = Settings.Secure.getString(contentResolver, "enabled_notification_listeners") ?: return false
        val me = ComponentName(this, MediaWatcher::class.java).flattenToString()
        return flat.split(":").any { it == me }
    }

    private fun batteryFree() = getSystemService(PowerManager::class.java).isIgnoringBatteryOptimizations(packageName)

    private data class Step(val ok: Boolean, val label: String, val action: () -> Unit)

    private fun steps() = listOf(
        Step(listenerEnabled(), "Acesso a notificações (detectar o play)") {
            startActivity(Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS))
        },
        Step(batteryFree(), "Bateria sem restrição (rodar em segundo plano)") {
            @Suppress("BatteryLife")
            startActivity(Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, Uri.parse("package:$packageName")))
        },
        Step(Balloon.canShow(this), "Balão sobre outros apps (mostrar a bateria)") {
            startActivity(Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:$packageName")))
        },
        Step(checkSelfPermission(Manifest.permission.BLUETOOTH_SCAN) == PackageManager.PERMISSION_GRANTED,
            "Dispositivos próximos (ler a bateria)") {
            requestPermissions(arrayOf(Manifest.permission.BLUETOOTH_SCAN), 2)
        },
    )

    private var lastSteps = ""

    private fun update() {
        val agent = Agent.instance
        where.text = when {
            agent == null -> "Agente parado — libere o acesso a notificações"
            agent.isConnected() -> "Conectado a este Tab"
            else -> "Em outro aparelho"
        }
        where.setTextColor(if (agent?.isConnected() == true) accent else Color.WHITE)

        val st = PodsState.fresh()
        pods.status = st
        podsHint.text = if (st == null) "Abra o estojo perto do Tab para ver a bateria" else "bateria em passos de 10%"

        val list = steps()
        val key = list.joinToString { it.ok.toString() }
        if (key != lastSteps) {
            lastSteps = key
            setupList.removeAllViews()
            for (s in list) {
                setupList.addView(LinearLayout(this).apply {
                    orientation = LinearLayout.HORIZONTAL
                    gravity = Gravity.CENTER_VERTICAL
                    setPadding(0, dp(6), 0, dp(6))
                    addView(TextView(context).apply {
                        text = if (s.ok) "✓" else "•"
                        setTextColor(if (s.ok) Color.parseColor("#34D399") else Color.parseColor("#FBBF24"))
                        textSize = 18f
                        layoutParams = LinearLayout.LayoutParams(dp(28), -2)
                    })
                    addView(TextView(context).apply {
                        text = s.label; setTextColor(if (s.ok) muted else Color.WHITE); textSize = 14f
                        layoutParams = LinearLayout.LayoutParams(0, -2, 1f)
                    })
                    if (!s.ok) addView(TextView(context).apply {
                        text = "Liberar"; setTextColor(accent); textSize = 14f; paint.isFakeBoldText = true
                        setPadding(dp(12), dp(8), 0, dp(8))
                        setOnClickListener { s.action() }
                    })
                })
            }
            setupCard.visibility = if (list.all { it.ok }) View.GONE else View.VISIBLE
        }
        if (logOpen) logView.text = AgentLog.text()
    }
}
