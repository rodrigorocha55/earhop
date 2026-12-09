package dev.rodrigo.airswitch

import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.graphics.Shader
import android.view.View

/** Desenho próprio do fone (esquerdo, direito, estojo) com anéis de bateria. */
class PodsView(context: Context) : View(context) {

    var status: PodsStatus? = null
        set(v) { field = v; invalidate() }

    private val d = resources.displayMetrics.density
    private val body = Paint(Paint.ANTI_ALIAS_FLAG)
    private val tip = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = Color.parseColor("#B9C8DA") }
    private val ringBg = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE; strokeWidth = 5 * d; color = Color.parseColor("#33FFFFFF")
    }
    private val ring = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE; strokeWidth = 5 * d; strokeCap = Paint.Cap.ROUND
    }
    private val text = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.WHITE; textSize = 15 * d; textAlign = Paint.Align.CENTER; isFakeBoldText = true
    }
    private val label = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.parseColor("#B3FFFFFF"); textSize = 12 * d; textAlign = Paint.Align.CENTER
    }

    override fun onMeasure(w: Int, h: Int) {
        setMeasuredDimension(getDefaultSize(suggestedMinimumWidth, w), (150 * d).toInt())
    }

    private fun ringColor(p: Int?) = when {
        p == null -> Color.GRAY
        p <= 20 -> Color.parseColor("#F87171")
        p <= 40 -> Color.parseColor("#FBBF24")
        else -> Color.parseColor("#34D399")
    }

    override fun onDraw(c: Canvas) {
        val s = status
        val col = width / 3f
        val cy = 58 * d
        val r = 40 * d
        body.shader = LinearGradient(0f, cy - r, 0f, cy + r, Color.WHITE, Color.parseColor("#DCE7F3"), Shader.TileMode.CLAMP)

        val items = listOf(
            Triple("Esquerdo", s?.left, s?.chargingLeft == true),
            Triple("Direito", s?.right, s?.chargingRight == true),
            Triple("Estojo", s?.case, s?.chargingCase == true),
        )
        items.forEachIndexed { i, (name, pct, charging) ->
            val cx = col * i + col / 2
            // anel de bateria
            val oval = RectF(cx - r, cy - r, cx + r, cy + r)
            c.drawArc(oval, 0f, 360f, false, ringBg)
            if (pct != null) {
                ring.color = ringColor(pct)
                c.drawArc(oval, -90f, 360f * pct / 100f, false, ring)
            }
            // desenho
            c.save()
            when (i) {
                0 -> drawBud(c, cx, cy, mirror = false)
                1 -> drawBud(c, cx, cy, mirror = true)
                else -> drawCase(c, cx, cy)
            }
            c.restore()
            // textos
            val pctTxt = (pct?.let { "$it%" } ?: "--") + if (charging) " ⚡" else ""
            c.drawText(pctTxt, cx, cy + r + 24 * d, text)
            c.drawText(name, cx, cy + r + 42 * d, label)
        }
    }

    private fun drawBud(c: Canvas, cx: Float, cy: Float, mirror: Boolean) {
        c.translate(cx, cy - 3 * d)
        if (mirror) c.scale(-1f, 1f)
        c.rotate(14f)
        val k = d * 0.34f
        c.drawRoundRect(RectF(-16 * k, -6 * k, 16 * k, 90 * k), 16 * k, 16 * k, body)
        c.drawCircle(0f, -30 * k, 44 * k, body)
        c.drawOval(RectF(20 * k, -62 * k, 60 * k, -14 * k), tip)
    }

    private fun drawCase(c: Canvas, cx: Float, cy: Float) {
        val w = 26 * d
        val h = 20 * d
        val rect = RectF(cx - w, cy - h, cx + w, cy + h)
        c.drawRoundRect(rect, 14 * d, 14 * d, body)
        val line = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = Color.parseColor("#9FB3C8"); strokeWidth = 1.5f * d }
        c.drawLine(cx - w + 4 * d, cy - h * 0.35f, cx + w - 4 * d, cy - h * 0.35f, line)
        val led = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = Color.parseColor("#34D399") }
        c.drawCircle(cx, cy + h * 0.25f, 2.5f * d, led)
    }
}
