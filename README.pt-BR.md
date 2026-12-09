<p align="center">
  <img src="art/icon-1024.png" width="128" alt="Ícone do EarHop">
</p>

<h1 align="center">EarHop</h1>

<p align="center">
  <b>Troca automática de fones de ouvido entre iPhone, Android e Windows.</b><br>
  Ao iniciar uma reprodução em qualquer dispositivo, o fone é conectado a ele automaticamente. Sem nuvem e sem cadastro.
</p>

<p align="center">
  <img src="art/demo-pt.gif" width="720" alt="Animação: ao iniciar a reprodução no notebook, no tablet e no iPhone, o fone passa para o dispositivo">
<br>
  <a href="art/earhop-demo-pt.mp4">▶ Assista com som (10 s)</a>
</p>

<p align="center">
  <a href="README.md">English</a> · Português
</p>

> **Situação: versão de prévia.** O EarHop é utilizado diariamente com um iPhone 16, um Galaxy Tab S9 FE e um notebook com Windows, mas ainda não está pronto para uso geral. Consulte as [limitações conhecidas](#limitações-conhecidas).

---

## Motivação

A troca automática da Apple funciona apenas entre dispositivos Apple. Quem também utiliza um computador com Windows ou um dispositivo Android precisa abrir as configurações de Bluetooth e reconectar o fone manualmente, várias vezes ao dia.

O EarHop realiza essa troca por software. Fones como o AirPods Pro mantêm conexão com apenas um dispositivo por vez (não possuem multiponto), por isso o EarHop coordena a troca entre os dispositivos:

1. Uma reprodução é iniciada no notebook.
2. O notebook avisa os demais dispositivos da rede local que vai assumir o fone.
3. O dispositivo conectado pausa a reprodução e libera o fone.
4. O notebook conecta o fone e retoma o áudio, normalmente em cerca de 3 segundos.

## Recursos

- **Troca ao iniciar uma reprodução**: detecta quando uma mídia começa a tocar (YouTube, Spotify, áudios do WhatsApp etc.) e conecta o fone ao dispositivo.
- **Pausa no dispositivo anterior**: o áudio não continua tocando no dispositivo que perdeu o fone.
- **Nível de bateria**: ao abrir o estojo perto do computador ou do Android, exibe a bateria de cada fone e do estojo.
- **Controle manual** pela bandeja do Windows ou pelo app Android.
- **Qualquer fone Bluetooth**: selecione o seu fone na bandeja do Windows (Fone de ouvido) ou no app Android.
- **Somente na sua rede**: os dispositivos se comunicam pelo Wi-Fi ou pela sua própria VPN (por exemplo, Tailscale). Não há servidor nem coleta de dados.
- **Código do grupo**: somente dispositivos com o mesmo código aceitam comandos entre si.

## Instalação

| Dispositivo | Procedimento |
|---|---|
| **Windows 10/11** | Baixe o `EarHop-Setup.exe` em [Releases](../../releases/tag/dev-windows) e execute-o. Não requer privilégios de administrador. O EarHop fica na bandeja do sistema. |
| **Android 12 ou superior** (celular e tablet) | Baixe o `EarHop.apk` em [Releases](../../releases/tag/dev) e instale-o. Em seguida, conceda o acesso às notificações (para detectar reproduções) e a permissão de sobreposição a outros apps (para o aviso de bateria). |
| **iPhone** | Não é necessário instalar um app. Um atalho solicita aos demais dispositivos que liberem o fone e define o AirPods como destino de reprodução. Ele pode ser executado por uma automação (ao abrir um app de mídia) ou pelo Botão de Ação. Consulte o [guia do iPhone](docs/iphone.pt-BR.md). |

> **Android:** o Play Protect pode exibir um alerta para apps instalados fora da Play Store que solicitam acesso às notificações. Esse comportamento é esperado em uma versão de prévia.

## Limitações conhecidas

- **O atalho do iPhone requer o endereço IP** de um dos seus dispositivos, pois o app Atalhos não realiza descoberta automática.
- **O nível de bateria é exibido apenas para AirPods**, pois é obtido do anúncio Bluetooth da Apple.
- **O Android utiliza uma função não pública** do sistema, que pode ser alterada pelo Google em versões futuras.
- **A troca leva cerca de 3 segundos**, tempo necessário para a reconexão Bluetooth.

Detalhes técnicos, roteiro, créditos e instruções de compilação estão disponíveis no [README em inglês](README.md). Anotações de desenvolvimento: [docs/NOTAS-DEV.md](docs/NOTAS-DEV.md).

## Licença

[GPL-3.0](LICENSE). O EarHop pode ser utilizado, estudado, modificado e redistribuído. Versões modificadas distribuídas devem disponibilizar o código-fonte sob a mesma licença.

O EarHop não possui vínculo com a Apple. AirPods, iPhone e AirPods Pro são marcas registradas da Apple Inc.
