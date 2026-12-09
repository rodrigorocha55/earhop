# Contributing to EarHop

Thank you for helping! Contributions of every size are welcome, and you don't need to be a programmer to help.

## Ways to help

| What | How |
|---|---|
| **Test other headphones** | Try EarHop with your headphones (Galaxy Buds, Pixel Buds, Sony, Jabra…) and open a [headphones report](../../issues/new?template=headphones.yml), whether it works or not. |
| **Translate** | Add your language (see below). It is a good first contribution. |
| **Report a bug** | Open a [bug report](../../issues/new?template=bug.yml) and attach the log. |
| **Write code** | Pick an issue labeled `good first issue` or `help wanted`, comment that you are working on it, and open a pull request. |

## Translations

- **Android:** copy `android/app/src/main/res/values/strings.xml` to `values-<language>/strings.xml` (for example `values-es`) and translate the text between the tags.
- **Windows:** texts use `tr("Português", "English")` in `windows/src/ui.rs` and `windows/src/lib.rs`. For a new language, open an issue first so we can agree on how to add it.
- **Docs:** translated READMEs are named `README.<language>.md`.

## Where the logs are

- **Windows:** `%LOCALAPPDATA%\airswitch\agent.log` (tray menu → Open event log).
- **Android:** EarHop app → **Log** button.

## Development

```sh
# Windows (Rust, MSVC toolchain)
cd windows
cargo test --lib          # tests that run on any OS
cargo build --release

# Android (JDK 17, Gradle 8.11)
cd android
gradle assembleDebug
```

Every push builds the Windows installer and the Android APK on GitHub Actions.

### Project layout

| Path | What |
|---|---|
| `windows/src/lib.rs` | Bluetooth connect/disconnect, media detection, network protocol |
| `windows/src/group.rs` | Group code and message signing (shared format with Android) |
| `windows/src/ble.rs` | AirPods battery from Bluetooth advertisements |
| `windows/src/ui.rs` | Tray icon, panel, notification and dialogs |
| `android/app/src/main/java/.../Agent.kt` | Android equivalent of `lib.rs` |
| `android/app/src/main/java/.../Group.kt` | Android equivalent of `group.rs` |

If you change the network protocol or the message signing, change **both** Windows and Android and keep the shared test vector in `group.rs` and `Group.kt` passing.

## Pull requests

- Keep each pull request focused on one change.
- Describe what you tested and on which devices.
- By contributing, you agree that your contribution is licensed under the [GPL-3.0](LICENSE).

## Code of conduct

Be respectful and patient. Harassment or personal attacks are not tolerated.
