# airswitch

Troca automática do AirPods entre notebook (Windows), Galaxy Tab (Android) e iPhone.

- `windows/` — agente Rust (`cargo run -- list | connect | disconnect`)
- `android/` — app Android; o GitHub Actions publica o APK na release `dev`

## Reaproveitamento de projetos abertos

| Projeto | O que aproveitamos | Licença |
|---|---|---|
| [CAPod](https://github.com/d4rken-org/capod) | Técnica de conexão no Android (A2DP.connect por reflexão, só exige BLUETOOTH_CONNECT). Próximo: leitura dos anúncios BLE da Apple (fabricante 0x004C, tipo 0x07) para saber bateria, estojo aberto e fone no ouvido — gatilho "colocou no ouvido perto do aparelho X". | GPL-3.0 |
| [LibrePods](https://github.com/librepods-org/librepods) | Referência do protocolo AAP (detecção de ouvido com o fone conectado). No Samsung exige root, então só como referência. | GPL-3.0 |
| [ToothTray](https://github.com/m2jean/ToothTray) | Técnica do Windows: KSPROPERTY_ONESHOT_RECONNECT/DISCONNECT via IKsControl. | — |

Se copiarmos código do CAPod ou do LibrePods, este repositório passa a ser GPL-3.0.

## Roteiro

1. ✅ Windows conecta/desconecta por comando
2. ✅ iPhone puxa o fone via Atalhos ("Definir Destino de Reprodução")
3. ⏳ Android conecta/desconecta (app de teste nesta pasta)
4. Agentes em segundo plano + mensagens na rede local (Windows ↔ Android ↔ Atalhos do iPhone)
5. Gatilhos: mídia começou a tocar; fone colocado no ouvido (BLE, estilo CAPod)
