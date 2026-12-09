<p align="center">
  <img src="art/icon-1024.png" width="128" alt="EarHop icon">
</p>

<h1 align="center">EarHop</h1>

<p align="center">
  <b>Automatic headphone switching between iPhone, Android and Windows.</b><br>
  Start playing on any of your devices and your headphones connect to it automatically. No cloud, no account.
</p>

<p align="center">
  <img src="art/demo-en.gif" width="720" alt="Animation: pressing play on the PC, tablet and iPhone moves the headphones to that device">
<br>
  <a href="art/earhop-demo-en.mp4">▶ Watch with sound (10 s)</a>
</p>

<p align="center">
  English · <a href="README.pt-BR.md">Português</a>
</p>

> **Status: early preview.** It works every day on the author's iPhone 16, Galaxy Tab S9 FE and a Windows laptop, but it is not ready for everyone yet. See [Known limitations](#known-limitations).

---

## Why

Apple's automatic switching only works between Apple devices. If you also use a Windows PC or an Android tablet, you end up opening Bluetooth settings and reconnecting by hand, many times a day.

EarHop does the switching in software. Earbuds like the AirPods Pro can only stay connected to one device at a time (no multipoint), so EarHop makes your devices take turns:

1. You press play on the laptop.
2. The laptop tells your other devices on the local network: "I'm taking the earbuds."
3. The device that has them pauses what it was playing and disconnects.
4. The laptop connects and your audio resumes, usually in about 3 seconds.

## Features

- **Switches on play.** It detects when media starts playing (YouTube, Spotify, WhatsApp audio…) and pulls the earbuds over.
- **Pauses the device you left.** Nothing keeps playing to nobody.
- **Battery at a glance.** Open the case near your PC or tablet to see the left, right and case battery.
- **Manual control** from the Windows tray or the Android app.
- **Any Bluetooth headphones**: choose yours in the Windows tray menu or in the Android app.
- **Group code**: only devices that share the same code accept each other's commands.
- **Local only.** Devices talk over your Wi-Fi or your own VPN (for example Tailscale). There is no server and no data collection.

## Install

| Device | How |
|---|---|
| **Windows 10/11** | Download `EarHop-Setup.exe` from [Releases](../../releases/tag/dev-windows) and run it. No admin rights needed. EarHop lives in the system tray. |
| **Android 12+** (phones and tablets) | Download `EarHop.apk` from [Releases](../../releases/tag/dev) and install it. Then allow notification access (to see what's playing) and "display over other apps" (for the battery pop-up). |
| **iPhone** | No app needed. A Shortcut asks the other devices to release the earbuds, then sets the AirPods as the playback destination. You can run it from an automation (when a media app opens) or from the Action Button. See the [iPhone guide](docs/iphone.md). |

> **Android:** Play Protect may warn about apps that ask for notification access when they are not from the Play Store. This is expected for a sideloaded preview.

## How it works

| Part | Technique |
|---|---|
| Windows connect/disconnect | `KSPROPERTY_ONESHOT_RECONNECT` / `DISCONNECT` sent through `IKsControl` to the Bluetooth audio drivers (both the music and the hands-free profile) |
| Windows "is something playing?" | `GlobalSystemMediaTransportControlsSessionManager` |
| Android connect/disconnect | Hidden `BluetoothA2dp.connect()` called by reflection (needs only `BLUETOOTH_CONNECT`) |
| Android "is something playing?" | `NotificationListenerService` + `MediaSessionManager` |
| iPhone | Built-in Shortcuts: *Get Contents of URL* + *Set Playback Destination* |
| Battery | The BLE "proximity pairing" advertisement that AirPods broadcast (Apple manufacturer data, type `0x07`) |
| Device-to-device messages | UDP broadcast on port 47800 (`CLAIM`, `RELEASED`, `HELLO`), signed with HMAC-SHA256 using the group code, and a small HTTP endpoint on port 47801 for the iPhone |

## Known limitations

- **The iPhone Shortcut needs the IP address** of one of your devices. Shortcuts can't discover devices on its own.
- **Battery levels are shown for AirPods only**, because they come from Apple's Bluetooth advertisement.
- **Android uses a hidden API** that Google could change in a future version.
- **Switching takes about 3 seconds**, which is how long Bluetooth takes to reconnect.

## Roadmap

- [x] Group code and signed messages
- [ ] One-tap iPhone Shortcut link
- [x] Any Bluetooth headphones
- [ ] Switch when you put the earbuds in your ears
- [ ] Translations

## Contributing

Issues and pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md). Especially helpful:

- **translations**;
- **testing other earbuds** (Galaxy Buds, Pixel Buds, Sony…) and other phones and PCs;
- bug reports with the log file (`%LOCALAPPDATA%\airswitch\agent.log` on Windows, the "Log" button on Android).

## Build from source

```sh
# Windows (Rust, MSVC toolchain)
cd windows
cargo build --release          # target\release\airswitch-agent.exe (tray app) and airswitch.exe (CLI)

# Android (JDK 17, Gradle 8.11)
cd android
gradle assembleDebug
```

## Credits

- [CAPod](https://github.com/d4rken-org/capod): the idea of calling `BluetoothA2dp.connect()` by reflection on Android. No code was copied.
- [LibrePods](https://github.com/librepods-org/librepods): reference for how AirPods talk to devices.
- ToothTray: the `KSPROPERTY_ONESHOT_RECONNECT` technique on Windows.
- Icons inside the apps: [Lucide](https://lucide.dev) (ISC license).

## Code signing

See the [code signing policy](CODE_SIGNING_POLICY.md).

## License

[GPL-3.0](LICENSE). You can use, study, change and share EarHop. If you distribute a modified version, you must share its source code under the same license.

EarHop is not affiliated with Apple. AirPods, iPhone and AirPods Pro are trademarks of Apple Inc.
