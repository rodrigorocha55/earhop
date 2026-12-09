<p align="center">
  <img src="art/icon-1024.png" width="128" alt="Ícone do EarHop">
</p>

<h1 align="center">EarHop</h1>

<p align="center">
  <b>A troca automática do AirPods, agora entre iPhone, Android e Windows.</b><br>
  Dê play em qualquer aparelho e o fone pula para ele. Sem nuvem, sem conta.
</p>

<p align="center">
  <a href="README.md">English</a> · Português
</p>

> **Situação: versão de prévia.** Funciona todo dia no iPhone 16, no Galaxy Tab S9 FE e no notebook Windows do autor, mas ainda não está pronto para todo mundo. Veja as [limitações](#limitações).

---

## Por quê

A troca automática da Apple só funciona entre aparelhos da Apple. Quem também usa um PC com Windows ou um tablet Android acaba abrindo as configurações de Bluetooth e reconectando na mão, várias vezes por dia.

O EarHop faz a troca por software. Fones como o AirPods Pro só ficam conectados a um aparelho por vez (não têm multiponto), então o EarHop faz os aparelhos se revezarem:

1. Você dá play no notebook.
2. O notebook avisa os outros aparelhos na rede: "vou pegar o fone".
3. O aparelho que está com o fone pausa o que tocava e desconecta.
4. O notebook conecta e o áudio continua, em cerca de 3 segundos.

## Recursos

- **Troca ao dar play.** Percebe quando uma mídia começa a tocar (YouTube, Spotify, áudio do WhatsApp…) e puxa o fone.
- **Pausa no aparelho que ficou para trás.** Nada fica tocando para ninguém.
- **Bateria na hora.** Abra o estojo perto do PC ou do tablet para ver a bateria do fone esquerdo, do direito e do estojo.
- **Controle manual** pela bandeja do Windows ou pelo app Android: "Trazer o fone para cá" / "Soltar o fone".
- **Só na sua rede.** Os aparelhos conversam pelo Wi-Fi ou pela sua VPN (por exemplo, Tailscale). Não há servidor nem coleta de dados.

## Instalação

| Aparelho | Como |
|---|---|
| **Windows 10/11** | Baixe o `EarHop-Setup.exe` em [Releases](../../releases/tag/dev-windows) e execute. Não pede administrador. O EarHop fica na bandeja do sistema. |
| **Android 12+** | Baixe o `EarHop.apk` em [Releases](../../releases/tag/dev) e instale. Depois libere o acesso às notificações (para ver o que está tocando) e "sobrepor a outros apps" (para o balão da bateria). |
| **iPhone** | Não precisa de app. Um atalho pede aos outros aparelhos que soltem o fone e define o AirPods como destino do som. Pode rodar por automação (quando um app de mídia abre) ou pelo Botão de Ação. Veja o [guia do iPhone](docs/iphone.pt-BR.md). |

> **Android:** o Play Protect pode avisar sobre apps fora da Play Store que pedem acesso às notificações. É esperado numa prévia instalada por fora.

## Limitações

- **Ainda sem autenticação.** Qualquer aparelho na mesma rede pode mandar "soltar o fone". O pareamento com código vem antes do lançamento público.
- **O atalho do iPhone precisa do IP** de um dos seus aparelhos. O Atalhos não consegue achar os aparelhos sozinho.
- **O nome do fone está fixo em "AirPods"** por enquanto. Outros fones Bluetooth devem funcionar quando isso for configurável.
- **O Android usa uma função oculta** que o Google pode mudar numa versão futura.
- **A troca leva cerca de 3 segundos**, que é o tempo de reconexão do Bluetooth.

Detalhes técnicos, roteiro, créditos e como compilar estão no [README em inglês](README.md). Anotações de desenvolvimento: [docs/NOTAS-DEV.md](docs/NOTAS-DEV.md).

Licença: [GPL-3.0](LICENSE). Você pode usar, estudar, modificar e compartilhar. Quem distribuir uma versão modificada precisa abrir o código com a mesma licença.

O EarHop não tem relação com a Apple. AirPods, iPhone e AirPods Pro são marcas da Apple Inc.
