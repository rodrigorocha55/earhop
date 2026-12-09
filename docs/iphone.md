# iPhone setup

The iPhone needs no app. A Shortcut asks your other devices to release the earbuds, then moves the sound to your AirPods.

## 1. Install the Shortcut

Open the link on your iPhone: **(link coming soon)**

It asks two questions when you add it:

1. **Group code**: the 12 numbers shown in "Group code" on your PC (tray menu) or in the Android app.
2. **Device address**: the IP of **one** device that is usually on, like your PC. That device passes the message on to your other devices on the same Wi-Fi. If you use Tailscale, use its Tailscale IP (100.x.x.x) so it also works away from home.

Then open the Shortcut once and check that "Set Playback Destination" points to your AirPods.

## 2. Make it automatic

Shortcuts app → **Automation** → **+** → **App** → choose your media apps (YouTube, Spotify, WhatsApp, Instagram, X…) → **Is Opened** → **Run Immediately** → run the **EarHop** shortcut.

You can also put it on the **Action Button** (iPhone 15 Pro and later): Settings → Action Button → Shortcut → EarHop.

## Notes

- If the device in the Shortcut is off or unreachable, Shortcuts stops with an error. Shortcuts has no way to ignore that error.
- The address looks like `http://100.83.254.67:47801/release?k=123456789012`. You can test it in Safari: the page should say `ok`.
