package dev.rodrigo.airswitch

import android.content.ComponentName
import android.media.session.MediaController
import android.media.session.MediaSessionManager
import android.media.session.PlaybackState
import android.os.Handler
import android.os.Looper
import android.service.notification.NotificationListenerService

/**
 * Serviço de "acesso a notificações": é o jeito oficial de um app enxergar e
 * controlar a mídia dos outros apps. O sistema o mantém vivo enquanto o acesso
 * estiver liberado — por isso o agente roda aqui dentro.
 */
class MediaWatcher : NotificationListenerService() {

    private var agent: Agent? = null
    private val main = Handler(Looper.getMainLooper())
    private val watched = mutableMapOf<MediaSession2Key, Pair<MediaController, MediaController.Callback>>()

    private data class MediaSession2Key(val token: Any)

    private var initialized = false

    private val sessionsListener = MediaSessionManager.OnActiveSessionsChangedListener { list ->
        rewatch(list ?: emptyList())
    }

    override fun onListenerConnected() {
        agent = Agent(this, ::pausePlaying).also { it.start() }
        val msm = getSystemService(MediaSessionManager::class.java)
        val me = ComponentName(this, MediaWatcher::class.java)
        msm.addOnActiveSessionsChangedListener(sessionsListener, me, main)
        rewatch(msm.getActiveSessions(me))
        initialized = true
    }

    override fun onListenerDisconnected() {
        getSystemService(MediaSessionManager::class.java).removeOnActiveSessionsChangedListener(sessionsListener)
        watched.values.forEach { (c, cb) -> c.unregisterCallback(cb) }
        watched.clear()
        agent?.stop()
        agent = null
    }

    /** Pausa tudo que estiver tocando (chamado ao soltar o fone). */
    private fun pausePlaying(): Int {
        var n = 0
        for ((c, _) in watched.values.toList()) {
            if (c.playbackState?.state == PlaybackState.STATE_PLAYING) {
                c.transportControls.pause()
                n++
            }
        }
        return n
    }

    private fun rewatch(list: List<MediaController>) {
        val keys = list.map { MediaSession2Key(it.sessionToken) }.toSet()
        // remove sessões que sumiram
        watched.keys.filter { it !in keys }.forEach { k ->
            watched.remove(k)?.let { (c, cb) -> c.unregisterCallback(cb) }
        }
        // observa as novas
        for (c in list) {
            val k = MediaSession2Key(c.sessionToken)
            if (k in watched) continue
            var lastPlaying = c.playbackState?.state == PlaybackState.STATE_PLAYING
            val cb = object : MediaController.Callback() {
                override fun onPlaybackStateChanged(state: PlaybackState?) {
                    val playing = state?.state == PlaybackState.STATE_PLAYING
                    if (playing && !lastPlaying) agent?.onPlaybackStarted(c)
                    lastPlaying = playing
                }
            }
            c.registerCallback(cb, main)
            watched[k] = c to cb
            // app que acabou de abrir já tocando
            if (initialized && lastPlaying) agent?.onPlaybackStarted(c)
        }
    }
}
