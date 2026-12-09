package dev.rodrigo.airswitch

import android.content.Context
import android.content.res.ColorStateList
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.drawable.GradientDrawable
import android.view.Gravity
import android.view.View
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView

/** Cores e peças de interface do EarHop (visual do canvas, estilo Material You). */
object Ui {
    const val ACCENT = 0xFF0E7490.toInt()      // marca
    const val TONAL = 0xFFCFFAFE.toInt()       // superfície tonal
    const val SURFACE = 0xFFFBF8FF.toInt()
    const val SURFACE_2 = 0xFFF0EDF6.toInt()
    const val ON_SURFACE = 0xFF1B1B21.toInt()
    const val ON_VARIANT = 0xFF46464F.toInt()
    const val OUTLINE = 0xFF767680.toInt()
    const val TRACK = 0xFFE3E1EC.toInt()
    const val OK = 0xFF2E7D32.toInt()
    const val WARN = 0xFFB26A00.toInt()
    const val LOW = 0xFFBA1A1A.toInt()

    fun dp(ctx: Context, v: Number) = (v.toFloat() * ctx.resources.displayMetrics.density).toInt()

    fun rounded(color: Int, radiusDp: Number, ctx: Context, stroke: Int? = null) = GradientDrawable().apply {
        setColor(color)
        cornerRadius = dp(ctx, radiusDp).toFloat()
        if (stroke != null) setStroke(dp(ctx, 1), stroke)
    }

    fun text(ctx: Context, s: String, sizeSp: Float, color: Int = ON_SURFACE, bold: Boolean = false) = TextView(ctx).apply {
        text = s
        textSize = sizeSp
        setTextColor(color)
        if (bold) typeface = android.graphics.Typeface.create("sans-serif-medium", android.graphics.Typeface.NORMAL)
    }

    fun icon(ctx: Context, res: Int, sizeDp: Int, color: Int) = ImageView(ctx).apply {
        setImageResource(res)
        imageTintList = ColorStateList.valueOf(color)
        layoutParams = LinearLayout.LayoutParams(dp(ctx, sizeDp), dp(ctx, sizeDp))
    }

    fun batteryColor(p: Int?) = when {
        p == null -> Color.GRAY
        p <= 20 -> LOW
        p <= 40 -> WARN
        else -> OK
    }

    fun pct(p: Int?) = p?.let { "$it%" } ?: "--"

    /** Valor com o raio de "carregando" ao lado. */
    fun pctRow(ctx: Context, p: Int?, charging: Boolean, sizeSp: Float) = LinearLayout(ctx).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER
        addView(text(ctx, pct(p), sizeSp, ON_SURFACE, bold = true))
        if (charging) addView(icon(ctx, R.drawable.ic_zap, 14, ACCENT).apply {
            contentDescription = ctx.getString(R.string.charging)
        })
    }

    fun ago(ctx: Context, ms: Long): String {
        val s = ((System.currentTimeMillis() - ms) / 1000).toInt()
        return when {
            s < 60 -> ctx.getString(R.string.ago_s, s)
            s < 3600 -> ctx.getString(R.string.ago_min, s / 60)
            else -> ctx.getString(R.string.ago_h, s / 3600)
        }
    }

    fun deviceIcon(kind: String) = when (kind) {
        "pc" -> R.drawable.ic_laptop
        "phone" -> R.drawable.ic_phone
        else -> R.drawable.ic_tablet
    }
}

/** Anel de bateria com o desenho do fone (ou do estojo) no meio. */
class RingIcon(ctx: Context, private val iconRes: Int) : View(ctx) {
    var percent: Int? = null
        set(v) { field = v; invalidate() }
    private val d = ctx.resources.displayMetrics.density
    private val track = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE; strokeWidth = 4 * d; color = Ui.TRACK }
    private val arc = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE; strokeWidth = 4 * d; strokeCap = Paint.Cap.ROUND }
    private val drawable = ctx.getDrawable(iconRes)!!.mutate().apply { setTint(Ui.ON_VARIANT) }

    override fun onMeasure(w: Int, h: Int) {
        val s = (48 * d).toInt()
        setMeasuredDimension(s, s)
    }

    override fun onDraw(c: Canvas) {
        val r = width / 2f - 3 * d
        val o = RectF(width / 2f - r, height / 2f - r, width / 2f + r, height / 2f + r)
        c.drawArc(o, 0f, 360f, false, track)
        percent?.let {
            arc.color = Ui.batteryColor(it)
            c.drawArc(o, -90f, 360f * it / 100f, false, arc)
        }
        val i = (20 * d).toInt()
        val l = (width - i) / 2
        val t = (height - i) / 2
        drawable.setBounds(l, t, l + i, t + i)
        drawable.draw(c)
    }
}
