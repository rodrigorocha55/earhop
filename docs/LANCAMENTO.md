# Plano de lançamento (aprendizados de projetos que viralizaram)

## Referências estudadas

| Projeto | O que é | Resultado | Lição principal |
|---|---|---|---|
| **LocalSend** | "Alternativa aberta ao AirDrop" entre Windows, Mac, Linux, Android e iPhone | ~98k ⭐ | A frase que viralizou no X foi "AirDrop agora funciona entre iPhone, Android e Windows". Sem conta, sem nuvem, só rede local. Muitas contribuições vêm de **traduções**. |
| **LibrePods** | Recursos exclusivos do AirPods no Android/Linux | ~28k ⭐, #1 no GitHub Trending, capa do Hacker News | Narrativa de "libertar" o AirPods do ecossistema da Apple. Mesmo exigindo root, o problema era desejado o bastante. |
| **CAPod** / **MagicPods** | Bateria e conexão do AirPods no Android / Windows | nicho, usuários fiéis | Mostram que o público existe, mas cada um resolve só um sistema. |
| Lançamentos "Show HN" de ferramentas abertas | — | 500–2.000 ⭐ por capa no HN | Título simples, README que "vende" em 5 segundos, responder todos os comentários. |

## O que copiar

1. **Uma frase que qualquer um entende e quer compartilhar.**
   Proposta: *"A troca automática do AirPods, agora entre iPhone, Android e Windows."*
   Mesma fórmula do LocalSend ("o recurso exclusivo da Apple, agora para todo mundo").
2. **Zero atrito para testar.** Download pronto na página de Releases (exe e APK), sem compilar, sem conta, sem nuvem.
   - iPhone: distribuir o atalho por **link do iCloud** (instala com um toque) em vez de pedir para montar na mão.
   - Configuração guiada: os aparelhos se encontram sozinhos e são pareados com um código, sem digitar IP.
3. **README que vende em 5 segundos:** logo, frase de uma linha, **GIF da troca acontecendo** (play no notebook → fone pula do iPhone), botões de download, e só depois os detalhes técnicos.
4. **Privacidade como argumento:** tudo na rede local ou na sua VPN (Tailscale), sem servidor, sem coleta de dados.
5. **Abrir portas para contribuidores** (é o critério do programa do Claude: 20+ colaboradores externos em 12 meses):
   - **traduções** (arquivos de texto simples, ótima porta de entrada);
   - **perfis de outros fones** (Galaxy Buds, Pixel Buds, Sony…): cada marca é uma contribuição natural;
   - issues marcadas como `good first issue`, `CONTRIBUTING.md`, modelos de issue.
6. **Licença OSI**: escolhida GPL-3.0 e créditos claros às referências.

## O que evitar

- **Lançar cedo demais:** tráfego que chega e não consegue instalar não volta. Lançar só com instalação simples e funcionando.
- Título com hype ou pedido de estrela. No HN, votos combinados derrubam o post.
- Usar logo, imagens ou fontes da Apple (o LibrePods avisa que são da Apple). Nome e desenhos próprios.

## Pré-requisitos técnicos antes do lançamento

- [ ] Nome definitivo (sem "Air"/"Pods" no nome; "compatível com AirPods" só na descrição) e checagem no INPI/GitHub
- [ ] Segurança: pareamento entre aparelhos com código + mensagens autenticadas
- [ ] Descoberta automática na rede (sem digitar IP)
- [ ] Atalho do iPhone por link do iCloud + página explicando a automação
- [x] Instalador do Windows com um clique (sem PowerShell)
- [ ] Nome do fone configurável (funciona com qualquer fone Bluetooth)
- [x] README em inglês (alcance global) + português
- [ ] Textos do app em arquivo de tradução (pt-BR, en)
- [ ] GIF/vídeo curto da troca entre os três aparelhos
- [ ] Riscos documentados: método oculto do Android; verificação de desenvolvedor do Google (global em 2027)

## Roteiro do dia do lançamento

1. **Reddit** (onde o público já está): r/airpods, r/Android, r/Windows11, r/opensource, r/SideProject. Mesmo título, adaptado a cada comunidade, respeitando as regras de autopromoção.
2. **Hacker News**, `Show HN: <Nome> – AirPods auto-switching between iPhone, Android and Windows`, num dia útil entre 9h e 10h (horário de Nova York, 10h–11h em Brasília). Primeiro comentário do autor contando a história (programador de CNC que cansou de reconectar o fone).
3. **X / Bluesky / Mastodon** com o GIF.
4. Responder **todos** os comentários nas primeiras horas; transformar pedidos em issues.
5. Se o post do HN não decolar, pedir a "segunda chance" por e-mail (hn@ycombinator.com).

## Depois do lançamento

- Lançar versões com frequência (sinal de projeto vivo), changelog curto.
- Agradecer contribuidores no README.
- Acompanhar os critérios do Claude for Open Source (20+ colaboradores externos com PR aceito em 12 meses; atividade nos últimos 90 dias).

## Textos prontos para o lançamento (em inglês)

### Hacker News

**Título:** `Show HN: EarHop – Automatic headphone switching between iPhone, Android and Windows`

**Link:** https://github.com/rodrigorocha55/earhop

**Primeiro comentário (do autor):**

> Hi HN! I program CNC machines for a living and use an iPhone, an Android tablet and a Windows laptop at the same time. My AirPods only switch automatically between Apple devices, so I was reconnecting them by hand many times a day.
>
> EarHop does the switching in software. When media starts playing on a device, it tells the others on the local network, the device that has the headphones pauses and disconnects, and the new one connects. It takes about 3 seconds, which is the Bluetooth reconnect time.
>
> - Windows: Rust, using KSPROPERTY_ONESHOT_RECONNECT through IKsControl and the system media controls.
> - Android: a notification listener to see playback, and the hidden BluetoothA2dp.connect() (idea from CAPod).
> - iPhone: no app; a Shortcut with "Set Playback Destination".
> - Devices only accept messages signed with a shared group code (HMAC-SHA256). No server, no account.
>
> It's an early preview, GPL-3.0. I'd love feedback, and reports from people with other headphones (Galaxy Buds, Sony, Pixel Buds…).

### Reddit (r/airpods, r/Android, r/Windows11, r/opensource, r/SideProject)

**Título:** `I made a free, open-source app so my AirPods switch automatically between my iPhone, Android tablet and Windows laptop`

> Apple's automatic switching only works between Apple devices, and I use all three at the same time. So I built EarHop: press play on any device and the headphones move to it in about 3 seconds. The device you left pauses on its own.
>
> - Windows installer and Android APK on GitHub; the iPhone only needs a Shortcut.
> - Works with any Bluetooth headphones (battery levels for AirPods).
> - Local network only, no account, no data collection. GPL-3.0.
>
> It's an early preview, so feedback and bug reports are very welcome: https://github.com/rodrigorocha55/earhop

Ajustar em cada comunidade: no r/Android, destacar o app Android; no r/Windows11, o instalador e a bandeja; no r/airpods, a troca com o iPhone. Ler as regras de autopromoção de cada uma antes de postar.

### X / Bluesky (com o vídeo `art/earhop-demo-en.mp4`)

> AirPods auto-switching, now between iPhone, Android and Windows. Press play anywhere, the headphones follow. Free and open source: https://github.com/rodrigorocha55/earhop
