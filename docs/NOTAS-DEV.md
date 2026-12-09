# airswitch

Troca automática do AirPods entre notebook (Windows), Galaxy Tab (Android) e iPhone.

- `windows/` — agente Rust (`cargo run -- list | connect | disconnect`)
- `android/` — app Android; o GitHub Actions publica o APK na release `dev`

## Reaproveitamento de projetos abertos

| Projeto | O que aproveitamos | Licença |
|---|---|---|
| [CAPod](https://github.com/d4rken-org/capod) | Técnica de conexão no Android (A2DP.connect por reflexão, só exige BLUETOOTH_CONNECT). Próximo: leitura dos anúncios BLE da Apple (fabricante 0x004C, tipo 0x07) para saber bateria, estojo aberto e fone no ouvido — gatilho "colocou no ouvido perto do aparelho X". | GPL-3.0 |
| [LibrePods](https://github.com/librepods-org/librepods) | Referência do protocolo AAP (detecção de ouvido com o fone conectado). No Samsung exige root, então só como referência. | GPL-3.0 |
| ToothTray | Técnica do Windows: KSPROPERTY_ONESHOT_RECONNECT/DISCONNECT via IKsControl. | — |

O repositório é GPL-3.0, então código do CAPod e do LibrePods pode ser reaproveitado (com crédito).

## Roteiro

1. ✅ Windows conecta/desconecta por comando
2. ✅ iPhone puxa o fone via Atalhos ("Definir Destino de Reprodução")
3. ✅ Android conecta/desconecta (A2DP.connect aceito no Galaxy Tab S9 FE; HFP conecta sozinho)
4. ✅ Agentes em segundo plano + mensagens na rede local (Windows ↔ Android ↔ Atalhos do iPhone); Windows inicia com o sistema (`windows/install.ps1`)
5. ✅ Gatilho "mídia começou a tocar" (Windows e Android); iPhone por automação/Botão de Ação
6. Gatilho "fone colocado no ouvido" (BLE, estilo CAPod)

## iPhone (Atalhos) via Tailscale

Atalho "Puxar AirPods": Obter Conteúdo do URL `http://<notebook>:47801/release` → Obter Conteúdo do URL `http://<tab>:47801/release` → Definir Destino de Reprodução › AirPods. Automação: App "É aberto" (apps de mídia), executar sem perguntar.

Problemas já resolvidos:
- Windows: Tailscale com "Shields Up" bloqueia conexões de entrada → `tailscale set --shields-up=false`.
- Android: Tailscale desatualizado impedia conexões de entrada no Tab.
