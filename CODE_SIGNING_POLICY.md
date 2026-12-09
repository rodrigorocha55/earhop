# Code signing policy

Free code signing for Windows is provided by [SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org) (once the project's application is approved; until then, the Windows installer is unsigned).

## Scope

Only the Windows installer `EarHop-Setup.exe` and the executables it contains (`EarHop.exe`, `earhop-cli.exe`) are signed. They are built by GitHub Actions (`.github/workflows/windows.yml`) on GitHub-hosted runners, directly from the source code in this public repository. No binaries are built or signed on personal machines.

## Team roles

| Role | Who |
|---|---|
| Committers and reviewers | [@rodrigorocha55](https://github.com/rodrigorocha55) |
| Approvers | [@rodrigorocha55](https://github.com/rodrigorocha55) |

External contributions are accepted only through pull requests reviewed by a committer.

## Privacy

EarHop does not send any data outside your local network or your own VPN. Devices exchange messages only with each other, signed with a group code that you choose. The program does not collect, store or transmit personal information, and does not connect to any server run by the project.
