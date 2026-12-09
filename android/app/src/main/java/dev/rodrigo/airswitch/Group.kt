package dev.rodrigo.airswitch

import java.security.SecureRandom
import javax.crypto.Mac
import javax.crypto.spec.SecretKeySpec
import kotlin.math.abs

/**
 * Código do grupo: só aparelhos com o mesmo código obedecem às mensagens uns dos outros.
 * Mesmo formato do Windows (windows/src/group.rs):
 *   EH1 <segundos unix> <nonce 8 hex> <mac 32 hex> <conteúdo>
 *   mac = HMAC-SHA256(chave = 12 dígitos, texto = "EH1 <ts> <nonce> <conteúdo>"), 16 primeiros bytes.
 */
object Group {
    const val DIGITS = 12
    private const val WINDOW_S = 60L
    private val rnd = SecureRandom()

    fun normalize(code: String): String? = code.filter { it.isDigit() }.takeIf { it.length == DIGITS }

    fun pretty(code: String) = code.chunked(4).joinToString(" ")

    fun newCode(): String = (1..DIGITS).joinToString("") { rnd.nextInt(10).toString() }

    private fun mac(code: String, signed: String): String {
        val m = Mac.getInstance("HmacSHA256")
        m.init(SecretKeySpec(code.toByteArray(), "HmacSHA256"))
        return m.doFinal(signed.toByteArray()).take(16).joinToString("") { "%02x".format(it) }
    }

    fun signAt(code: String, payload: String, ts: Long, nonce: String): String =
        "EH1 $ts $nonce ${mac(code, "EH1 $ts $nonce $payload")} $payload"

    fun now() = System.currentTimeMillis() / 1000

    fun sign(code: String, payload: String) = signAt(code, payload, now(), "%08x".format(rnd.nextInt()))

    sealed class Result {
        data class Ok(val payload: String) : Result()
        object Format : Result()
        object WrongGroup : Result()
        data class Clock(val diff: Long) : Result()
        object Repeated : Result()
    }

    /** Lembra os últimos nonces para descartar mensagens repetidas. */
    class Verifier {
        private val seen = ArrayDeque<String>()

        @Synchronized
        fun check(code: String, msg: String, now: Long = now()): Result {
            val p = msg.trim().split(" ", limit = 5)
            if (p.size < 5 || p[0] != "EH1") return Result.Format
            val ts = p[1].toLongOrNull() ?: return Result.Format
            val (nonce, got, payload) = Triple(p[2], p[3], p[4])
            val want = mac(code, "EH1 $ts $nonce $payload")
            if (!java.security.MessageDigest.isEqual(got.toByteArray(), want.toByteArray())) return Result.WrongGroup
            if (abs(now - ts) > WINDOW_S) return Result.Clock(now - ts)
            val key = "$ts$nonce"
            if (key in seen) return Result.Repeated
            seen.addLast(key)
            while (seen.size > 256) seen.removeFirst()
            return Result.Ok(payload)
        }
    }

    /** O `k=` da URL confere com o código? (o atalho do iPhone manda /release?k=123456789012) */
    fun urlOk(code: String, path: String): Boolean {
        val q = path.substringAfter('?', "")
        val k = q.split('&').firstOrNull { it.startsWith("k=") }?.removePrefix("k=") ?: return false
        return normalize(k.replace("%20", "")) == code
    }

    /** Autoteste com o mesmo vetor do Windows (roda uma vez ao iniciar; falha aparece no registro). */
    fun selfTest(): Boolean =
        signAt("123456789012", "CLAIM NOTE", 1765296000, "a1b2c3d4") ==
            "EH1 1765296000 a1b2c3d4 79e5e8150fd3ce77683606518566773e CLAIM NOTE"
}
