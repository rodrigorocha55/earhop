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

## 3. Create the automation

Still in the Shortcuts app, paste the text below to create the automation. Edit the list of apps if you like:

```
Create a personal automation that runs the EarHop shortcut immediately, without asking and without notifying, whenever one of these apps is opened: YouTube, Spotify, WhatsApp, Instagram and X.
```

You can also put the Shortcut on the **Action Button** (iPhone 15 Pro and later): Settings → Action Button → Shortcut → EarHop.

## Notes

- If the device in the address is off or unreachable, Shortcuts stops with an error. Shortcuts has no way to ignore that error.
- To test the address, open it in Safari: the page should say `ok`. "codigo do grupo ausente ou errado" means the code in the address does not match your devices.
