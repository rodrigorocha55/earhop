package dev.rodrigo.airswitch

import android.Manifest
import android.app.Activity
import android.content.ComponentName
import android.content.Intent
import android.content.pm.PackageManager
import android.content.res.ColorStateList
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
import android.widget.Switch
import android.widget.TextView

/** Tela do EarHop (canvas "Android — balão e tela do app"). */
class MainActivity : Activity() {

    private lateinit var deviceName: TextView
    private lateinit var where: TextView
    private lateinit var event: TextView
    private lateinit var primary: Button
    private lateinit var devices: LinearLayout
    private lateinit var autoSwitch: Switch
    private lateinit var groupValue: TextView
    private lateinit var headsetValue: TextView
    private lateinit var setupCard: LinearLayout
    private lateinit var setupList: LinearLayout
    private lateinit var logView: TextView
    private val rings = mutableListOf<RingIcon>()
    private val pctRows = mutableListOf<LinearLayout>()
    private var logOpen = false
    private var lastDevicesKey = ""
    private var lastSteps = ""

    private val handler = Handler(Looper.getMainLooper())
    private val refresh = object : Runnable {
        override fun run() { update(); handler.postDelayed(this, 1000) }
    }

    private fun dp(v: Number) = Ui.dp(this, v)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.decorView.setBackgroundColor(Ui.SURFACE)
        window.statusBarColor = Ui.SURFACE

        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }

        // barra superior
        root.addView(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(4), dp(8), dp(4), dp(16))
            addView(ImageView(context).apply {
                setImageResource(R.mipmap.ic_launcher)
                layoutParams = LinearLayout.LayoutParams(dp(40), dp(40)).apply { marginEnd = dp(12) }
            })
            addView(Ui.text(context, "EarHop", 22f))
        })

        // cartão principal (tonal)
        root.addView(LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = Ui.rounded(Ui.TONAL, 28, context)
            setPadding(dp(20), dp(20), dp(20), dp(20))
            deviceName = Ui.text(context, "AirPods", 13f, Ui.ON_VARIANT)
            addView(deviceName)
            where = Ui.text(context, "", 22f, Ui.ON_SURFACE, bold = true)
            addView(where)
            event = Ui.text(context, "", 13f, Ui.ON_VARIANT)
            addView(event)

            addView(LinearLayout(context).apply {
                orientation = LinearLayout.HORIZONTAL
                setPadding(0, dp(16), 0, dp(16))
                listOf(R.drawable.ic_bud_left to getString(R.string.battery_left), R.drawable.ic_bud_right to getString(R.string.battery_right), R.drawable.ic_case to getString(R.string.battery_case))
                    .forEachIndexed { i, (res, name) ->
                        addView(LinearLayout(context).apply {
                            orientation = LinearLayout.VERTICAL
                            gravity = Gravity.CENTER_HORIZONTAL
                            background = Ui.rounded(0xFFFFFFFF.toInt(), 16, context)
                            setPadding(dp(8), dp(12), dp(8), dp(12))
                            layoutParams = LinearLayout.LayoutParams(0, -2, 1f).apply { if (i > 0) marginStart = dp(8) }
                            val ring = RingIcon(context, res).also { rings.add(it) }
                            addView(ring)
                            val row = Ui.pctRow(context, null, false, 16f).also { pctRows.add(it) }
                            addView(row)
                            addView(Ui.text(context, name, 12f, Ui.ON_VARIANT))
                        })
                    }
            })

            addView(LinearLayout(context).apply {
                orientation = LinearLayout.HORIZONTAL
                primary = Button(context).apply {
                    isAllCaps = false
                    textSize = 14f
                    setTextColor(0xFFFFFFFF.toInt())
                    background = Ui.rounded(Ui.ACCENT, 22, context)
                    layoutParams = LinearLayout.LayoutParams(0, dp(44), 1f)
                    setOnClickListener {
                        val a = Agent.instance ?: return@setOnClickListener
                        if (a.isConnected()) a.manualRelease() else Thread { a.manualClaim() }.start()
                    }
                }
                addView(primary)
                addView(Button(context).apply {
                    text = getString(R.string.log)
                    isAllCaps = false
                    textSize = 14f
                    setTextColor(Ui.ON_SURFACE)
                    background = Ui.rounded(0x00000000, 22, context, stroke = Ui.OUTLINE)
                    layoutParams = LinearLayout.LayoutParams(-2, dp(44)).apply { marginStart = dp(8) }
                    setPadding(dp(18), 0, dp(18), 0)
                    setOnClickListener {
                        logOpen = !logOpen
                        logView.visibility = if (logOpen) View.VISIBLE else View.GONE
                    }
                })
            })
        })

        // aparelhos
        root.addView(Ui.text(this, getString(R.string.your_devices), 14f, Ui.ON_VARIANT, bold = true).apply {
            setPadding(dp(8), dp(20), 0, dp(4))
        })
        devices = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        root.addView(devices)

        // troca automática
        root.addView(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            background = Ui.rounded(Ui.SURFACE_2, 16, context)
            setPadding(dp(16), dp(14), dp(16), dp(14))
            layoutParams = LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(12) }
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                layoutParams = LinearLayout.LayoutParams(0, -2, 1f)
                addView(Ui.text(context, getString(R.string.auto_switch), 14f, Ui.ON_SURFACE, bold = true))
                addView(Ui.text(context, getString(R.string.auto_switch_desc), 13f, Ui.ON_VARIANT))
            })
            autoSwitch = Switch(context).apply {
                thumbTintList = ColorStateList(arrayOf(intArrayOf(android.R.attr.state_checked), intArrayOf()), intArrayOf(0xFFFFFFFF.toInt(), Ui.OUTLINE))
                trackTintList = ColorStateList(arrayOf(intArrayOf(android.R.attr.state_checked), intArrayOf()), intArrayOf(Ui.ACCENT, Ui.TRACK))
                setOnCheckedChangeListener { _, on -> Agent.instance?.let { if (it.auto != on) it.auto = on } }
            }
            addView(autoSwitch)
        })

        // avisos (balões)
        root.addView(toggleRow(getString(R.string.notice_connect), getString(R.string.notice_connect_desc),
            { Agent.instance?.noticeConnect ?: true }, { v -> Agent.instance?.noticeConnect = v }))
        root.addView(toggleRow(getString(R.string.notice_case), getString(R.string.notice_case_desc),
            { Agent.instance?.noticeCase ?: true }, { v -> Agent.instance?.noticeCase = v }))

        // fone
        root.addView(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            background = Ui.rounded(Ui.SURFACE_2, 16, context)
            setPadding(dp(16), dp(14), dp(16), dp(14))
            layoutParams = LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(12) }
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                layoutParams = LinearLayout.LayoutParams(0, -2, 1f)
                addView(Ui.text(context, getString(R.string.headphones), 14f, Ui.ON_SURFACE, bold = true))
                headsetValue = Ui.text(context, "—", 13f, Ui.ON_VARIANT)
                addView(headsetValue)
            })
            addView(Ui.text(context, getString(R.string.change), 14f, Ui.ACCENT, bold = true).apply {
                setPadding(dp(12), dp(8), 0, dp(8))
            })
            setOnClickListener { chooseHeadset() }
        })

        // código do grupo
        root.addView(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            background = Ui.rounded(Ui.SURFACE_2, 16, context)
            setPadding(dp(16), dp(14), dp(16), dp(14))
            layoutParams = LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(12) }
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                layoutParams = LinearLayout.LayoutParams(0, -2, 1f)
                addView(Ui.text(context, getString(R.string.group_code), 14f, Ui.ON_SURFACE, bold = true))
                groupValue = Ui.text(context, "—", 13f, Ui.ON_VARIANT)
                addView(groupValue)
            })
            addView(Ui.text(context, getString(R.string.change), 14f, Ui.ACCENT, bold = true).apply {
                setPadding(dp(12), dp(8), 0, dp(8))
            })
            setOnClickListener { editGroup() }
        })

        // configuração (some quando tudo estiver ok)
        setupCard = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = Ui.rounded(0xFFFFF4E5.toInt(), 16, context)
            setPadding(dp(16), dp(14), dp(16), dp(10))
            layoutParams = LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(12) }
            addView(Ui.text(context, getString(R.string.pending_permissions), 14f, Ui.ON_SURFACE, bold = true))
            setupList = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
            addView(setupList)
        }
        root.addView(setupCard)

        logView = Ui.text(this, "", 12f, Ui.ON_VARIANT).apply {
            typeface = android.graphics.Typeface.MONOSPACE
            visibility = View.GONE
            setPadding(dp(8), dp(16), dp(8), 0)
        }
        root.addView(logView)

        val scroll = ScrollView(this).apply { addView(root) }
        scroll.setOnApplyWindowInsetsListener { v, insets ->
            val b = insets.getInsets(WindowInsets.Type.systemBars())
            v.setPadding(dp(16) + b.left, dp(8) + b.top, dp(16) + b.right, dp(16) + b.bottom)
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
        Step(listenerEnabled(), getString(R.string.perm_notifications)) {
            startActivity(Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS))
        },
        Step(batteryFree(), getString(R.string.perm_battery)) {
            @Suppress("BatteryLife")
            startActivity(Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, Uri.parse("package:$packageName")))
        },
        Step(Balloon.canShow(this), getString(R.string.perm_overlay)) {
            startActivity(Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:$packageName")))
        },
        Step(checkSelfPermission(Manifest.permission.BLUETOOTH_SCAN) == PackageManager.PERMISSION_GRANTED,
            getString(R.string.perm_nearby)) {
            requestPermissions(arrayOf(Manifest.permission.BLUETOOTH_SCAN), 2)
        },
    )

    /** Linha com título, descrição e chave liga/desliga. */
    private fun toggleRow(title: String, desc: String, get: () -> Boolean, set: (Boolean) -> Unit) =
        LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            background = Ui.rounded(Ui.SURFACE_2, 16, context)
            setPadding(dp(16), dp(14), dp(16), dp(14))
            layoutParams = LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(12) }
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                layoutParams = LinearLayout.LayoutParams(0, -2, 1f)
                addView(Ui.text(context, title, 14f, Ui.ON_SURFACE, bold = true))
                addView(Ui.text(context, desc, 13f, Ui.ON_VARIANT))
            })
            addView(Switch(context).apply {
                thumbTintList = ColorStateList(arrayOf(intArrayOf(android.R.attr.state_checked), intArrayOf()), intArrayOf(0xFFFFFFFF.toInt(), Ui.OUTLINE))
                trackTintList = ColorStateList(arrayOf(intArrayOf(android.R.attr.state_checked), intArrayOf()), intArrayOf(Ui.ACCENT, Ui.TRACK))
                isChecked = get()
                setOnCheckedChangeListener { _, on -> set(on) }
            })
        }

    /** Escolher qual fone pareado o EarHop controla. */
    private fun chooseHeadset() {
        val agent = Agent.instance ?: return
        val list = agent.headsetChoices()
        if (list.isEmpty()) {
            android.widget.Toast.makeText(this, getString(R.string.no_headphones), android.widget.Toast.LENGTH_LONG).show()
            return
        }
        val cur = list.indexOfFirst { it.contains(agent.headset, ignoreCase = true) }
        android.app.AlertDialog.Builder(this)
            .setTitle(R.string.select_headphones)
            .setSingleChoiceItems(list.toTypedArray(), cur) { d, i ->
                agent.headset = list[i]
                d.dismiss()
                update()
            }
            .setNegativeButton(R.string.cancel, null)
            .show()
    }

    /** Ver/trocar o código do grupo e copiar o endereço para o atalho do iPhone. */
    private fun editGroup() {
        val agent = Agent.instance ?: return
        val input = android.widget.EditText(this).apply {
            setText(Group.pretty(agent.group))
            inputType = android.text.InputType.TYPE_CLASS_PHONE
            textSize = 22f
            gravity = Gravity.CENTER
            setSelectAllOnFocus(true)
        }
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(24), dp(8), dp(24), 0)
            addView(Ui.text(context, getString(R.string.group_code_desc), 14f, Ui.ON_VARIANT))
            addView(input)
        }
        android.app.AlertDialog.Builder(this)
            .setTitle(R.string.group_code)
            .setView(box)
            .setPositiveButton(R.string.save) { _, _ ->
                if (Group.normalize(input.text.toString()) != null) agent.group = input.text.toString()
                else android.widget.Toast.makeText(this, getString(R.string.group_code_invalid), android.widget.Toast.LENGTH_LONG).show()
                update()
            }
            .setNeutralButton(R.string.copy_iphone_address) { _, _ ->
                getSystemService(android.content.ClipboardManager::class.java)
                    .setPrimaryClip(android.content.ClipData.newPlainText("EarHop", agent.iphoneUrl()))
            }
            .setNegativeButton(R.string.cancel, null)
            .show()
    }

    private fun update() {
        val agent = Agent.instance
        val here = agent?.isConnected() == true
        where.text = when {
            agent == null -> getString(R.string.service_inactive)
            here -> getString(R.string.connected_here)
            else -> getString(R.string.connected_elsewhere)
        }
        event.text = agent?.lastEvent?.let { "${it.first} · ${Ui.ago(this, it.second)}" } ?: ""
        event.visibility = if (event.text.isEmpty()) View.GONE else View.VISIBLE
        primary.text = getString(if (here) R.string.disconnect else R.string.connect_here)
        primary.isEnabled = agent != null

        // bateria
        val st = PodsState.fresh()
        val vals = listOf(Triple(st?.left, st?.chargingLeft == true, 0), Triple(st?.right, st?.chargingRight == true, 1), Triple(st?.case, st?.chargingCase == true, 2))
        for ((p, charging, i) in vals) {
            rings[i].percent = p
            val row = pctRows[i]
            (row.getChildAt(0) as TextView).text = Ui.pct(p)
            val hasZap = row.childCount > 1
            if (charging && !hasZap) row.addView(Ui.icon(this, R.drawable.ic_zap, 14, Ui.ACCENT))
            if (!charging && hasZap) row.removeViewAt(1)
        }

        // aparelhos
        if (agent != null) {
            if (autoSwitch.isChecked != agent.auto) autoSwitch.isChecked = agent.auto
            groupValue.text = Group.pretty(agent.group)
            headsetValue.text = agent.headset
            val now = System.currentTimeMillis()
            val list = buildList {
                add(Triple(getString(R.string.this_device, agent.me), agent.kind, getString(if (here) R.string.headphones_connected else R.string.available)))
                agent.peers.toSortedMap().forEach { (name, p) ->
                    val state = when {
                        name == "iPhone" -> getString(R.string.via_shortcuts)
                        now - p.seen < 35_000 -> getString(R.string.available)
                        else -> getString(R.string.last_seen, Ui.ago(this@MainActivity, p.seen))
                    }
                    add(Triple(name, p.kind, state))
                }
            }
            val key = list.joinToString() + here
            if (key != lastDevicesKey) {
                lastDevicesKey = key
                devices.removeAllViews()
                list.forEachIndexed { i, (name, kind, state) ->
                    devices.addView(LinearLayout(this).apply {
                        orientation = LinearLayout.HORIZONTAL
                        gravity = Gravity.CENTER_VERTICAL
                        setPadding(dp(8), dp(10), dp(8), dp(10))
                        addView(LinearLayout(context).apply {
                            gravity = Gravity.CENTER
                            background = Ui.rounded(Ui.TRACK, 20, context)
                            layoutParams = LinearLayout.LayoutParams(dp(40), dp(40)).apply { marginEnd = dp(16) }
                            addView(Ui.icon(context, Ui.deviceIcon(kind), 20, Ui.ON_VARIANT))
                        })
                        addView(LinearLayout(context).apply {
                            orientation = LinearLayout.VERTICAL
                            layoutParams = LinearLayout.LayoutParams(0, -2, 1f)
                            addView(Ui.text(context, name, 16f))
                            addView(Ui.text(context, state, 13f, Ui.ON_VARIANT))
                        })
                        if (i == 0 && here) addView(Ui.text(context, getString(R.string.active), 13f, Ui.ACCENT, bold = true))
                    })
                }
            }
        }

        // configuração
        val list = steps()
        val key = list.joinToString { it.ok.toString() }
        if (key != lastSteps) {
            lastSteps = key
            setupList.removeAllViews()
            for (s in list.filter { !it.ok }) {
                setupList.addView(LinearLayout(this).apply {
                    orientation = LinearLayout.HORIZONTAL
                    gravity = Gravity.CENTER_VERTICAL
                    setPadding(0, dp(6), 0, dp(6))
                    addView(Ui.text(context, s.label, 14f).apply { layoutParams = LinearLayout.LayoutParams(0, -2, 1f) })
                    addView(Ui.text(context, getString(R.string.allow), 14f, Ui.ACCENT, bold = true).apply {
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
