# iPhone setup

The iPhone needs no app. A Shortcut asks your other devices to release the headphones, then sets them as the playback destination. You create the Shortcut and the automation in the Shortcuts app by pasting the texts below.

## 1. Get your EarHop address

- **Windows:** tray menu → **Group code…** → **Copy**.
- **Android:** **Group code** → **Copy iPhone address**.

It looks like `http://192.168.0.50:47801/release?k=123456789012`. Use the address of **one** device that is usually on, like your PC: it passes the request on to your other devices on the same Wi-Fi.

If you use Tailscale, replace the IP with that device's Tailscale IP (100.x.x.x) so the Shortcut also works away from home.

## 2. Create the Shortcut

In the Shortcuts app, create a new shortcut from a description and paste the text below. Replace `[EARHOP ADDRESS]` with the address you copied and `[HEADPHONES NAME]` with your headphones' name (for example, "Maria's AirPods Pro"):

```
Create a shortcut named EarHop with exactly these two actions, in this order:
1. Get contents of URL [EARHOP ADDRESS] using the GET method, with no headers and no body.
2. Set playback destination to [HEADPHONES NAME].
Do not add any other action, question or notification.
```

Run it once to check that the headphones connect to the iPhone.

## 3. Choose how the Shortcut runs

The iPhone does not let a shortcut detect when playback starts, as Windows and Android do. So there are two ways to trigger it, and you can use both.

### Option A: automation when an app opens

The Shortcut runs every time one of the chosen apps is opened, **even if nothing is played**. For example, opening WhatsApp just to reply to a message moves the headphones to the iPhone and pauses the music playing on your PC.

So include only apps you mainly use to listen or watch, such as YouTube, Spotify, Deezer, Netflix and podcast apps. Messaging and social apps (WhatsApp, Instagram, X) tend to cause unwanted switches.

To create the automation, paste the text below in the Shortcuts app and edit the list of apps:

```
Create a personal automation that runs the EarHop shortcut immediately, without asking and without notifying, whenever one of these apps is opened: YouTube and Spotify.
```

### Option B: Action Button (iPhone 15 Pro and later)

The headphones move to the iPhone only when you press the Action Button. This is the most predictable option and avoids unwanted switches, so it suits messaging and social apps.

To set it up: Settings → Action Button → Shortcut → EarHop.

### Recommendation

Use the automation for audio and video apps, and the Action Button for everything else, like listening to a WhatsApp voice message or watching a video on Instagram.

## Notes

- If the device in the address is off or unreachable, Shortcuts stops with an error. Shortcuts has no way to ignore that error.
- To test the address, open it in Safari: the page should say `ok`. "codigo do grupo ausente ou errado" means the code in the address does not match your devices.
