package dev.rodrigo.airswitch

import android.content.Context
import android.graphics.PixelFormat
import android.graphics.drawable.GradientDrawable
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import android.view.Gravity
import android.view.View
import android.view.WindowManager
import android.widget.LinearLayout

/**
 * Balão flutuante com o fone e a bateria (estilo "abriu o estojo").
 * Precisa da permissão "Aparecer sobre outros apps".
 */
object Balloon {
    private val main = Handler(Looper.getMainLooper())
    private var current: View? = null
    private var lastShownAt = 0L

    fun canShow(ctx: Context) = Settings.canDrawOverlays(ctx)

    fun show(ctx: Context, title: String, status: PodsStatus?) {
        if (!canShow(ctx)) return
        val now = System.currentTimeMillis()
        if (now - lastShownAt < 8_000) return // evita balões repetidos
        lastShownAt = now
        main.post { showNow(ctx.applicationContext, title, status) }
    }

    private fun showNow(ctx: Context, title: String, status: PodsStatus?) {
        val wm = ctx.getSystemService(WindowManager::class.java)
        current?.let { runCatching { wm.removeView(it) } }
        val d = ctx.resources.displayMetrics.density

        val hs = Agent.instance?.headset ?: "AirPods"
        val sub = Agent.instance?.lastEvent?.first?.let { "$hs · $it" } ?: hs
        val card = LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            setPadding((20 * d).toInt(), (20 * d).toInt(), (20 * d).toInt(), (12 * d).toInt())
            background = GradientDrawable().apply { setColor(Ui.SURFACE); cornerRadius = 28 * d }
            elevation = 12 * d
            // cabeçalho: ícone + título + subtítulo
            addView(LinearLayout(ctx).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                addView(android.widget.ImageView(ctx).apply {
                    setImageResource(R.mipmap.ic_launcher)
                    layoutParams = LinearLayout.LayoutParams((32 * d).toInt(), (32 * d).toInt()).apply { marginEnd = (12 * d).toInt() }
                })
                addView(LinearLayout(ctx).apply {
                    orientation = LinearLayout.VERTICAL
                    addView(Ui.text(ctx, title, 17f, Ui.ON_SURFACE, bold = true))
                    addView(Ui.text(ctx, sub, 13f, Ui.ON_VARIANT))
                })
            })
            // bateria
            addView(LinearLayout(ctx).apply {
                orientation = LinearLayout.HORIZONTAL
                setPadding(0, (16 * d).toInt(), 0, (12 * d).toInt())
                val vals = listOf(
                    Triple(ctx.getString(R.string.battery_left), status?.left, status?.chargingLeft == true),
                    Triple(ctx.getString(R.string.battery_right), status?.right, status?.chargingRight == true),
                    Triple(ctx.getString(R.string.battery_case), status?.case, status?.chargingCase == true),
                )
                vals.forEachIndexed { i, (name, p, charging) ->
                    addView(LinearLayout(ctx).apply {
                        orientation = LinearLayout.VERTICAL
                        gravity = Gravity.CENTER_HORIZONTAL
                        background = GradientDrawable().apply { setColor(Ui.TONAL); cornerRadius = 16 * d }
                        setPadding(0, (12 * d).toInt(), 0, (12 * d).toInt())
                        layoutParams = LinearLayout.LayoutParams(0, -2, 1f).apply { if (i > 0) marginStart = (8 * d).toInt() }
                        addView(Ui.pctRow(ctx, p, charging, 18f))
                        addView(Ui.text(ctx, name, 12f, Ui.ON_VARIANT))
                    })
                }
            })
            // alça
            addView(View(ctx).apply {
                background = GradientDrawable().apply { setColor(0xFFC7C5D0.toInt()); cornerRadius = 2 * d }
                layoutParams = LinearLayout.LayoutParams((36 * d).toInt(), (4 * d).toInt()).apply { gravity = Gravity.CENTER_HORIZONTAL }
            })
            setOnClickListener { hide(ctx) }
        }

        val lp = WindowManager.LayoutParams(
            (ctx.resources.displayMetrics.widthPixels - (24 * d).toInt()).coerceAtMost((420 * d).toInt()),
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,
            PixelFormat.TRANSLUCENT,
        ).apply {
            gravity = Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL
            y = (24 * d).toInt()
        }

        card.alpha = 0f
        card.translationY = 80 * d
        runCatching { wm.addView(card, lp) }.onFailure { return }
        current = card
        card.animate().alpha(1f).translationY(0f).setDuration(250).start()
        main.postDelayed({ hide(ctx) }, 4500)
    }

    private fun hide(ctx: Context) {
        val v = current ?: return
        current = null
        v.animate().alpha(0f).translationY(60 * ctx.resources.displayMetrics.density).setDuration(200)
            .withEndAction { runCatching { ctx.getSystemService(WindowManager::class.java).removeView(v) } }
            .start()
    }
}
