package dev.rodrigo.airswitch

import android.content.Context
import android.graphics.Color
import android.graphics.PixelFormat
import android.graphics.drawable.GradientDrawable
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import android.view.Gravity
import android.view.View
import android.view.WindowManager
import android.widget.LinearLayout
import android.widget.TextView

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

        val card = LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            setPadding((20 * d).toInt(), (16 * d).toInt(), (20 * d).toInt(), (12 * d).toInt())
            background = GradientDrawable(
                GradientDrawable.Orientation.TL_BR,
                intArrayOf(Color.parseColor("#F01E3A8A"), Color.parseColor("#F00E7490")),
            ).apply { cornerRadius = 28 * d }
            elevation = 12 * d
            addView(TextView(ctx).apply {
                text = title
                setTextColor(Color.WHITE)
                textSize = 16f
                gravity = Gravity.CENTER
                paint.isFakeBoldText = true
            })
            addView(PodsView(ctx).apply { this.status = status })
            setOnClickListener { hide(ctx) }
        }

        val lp = WindowManager.LayoutParams(
            (340 * d).toInt(),
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,
            PixelFormat.TRANSLUCENT,
        ).apply {
            gravity = Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL
            y = (48 * d).toInt()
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
