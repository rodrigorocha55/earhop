# Configuração do iPhone

O iPhone não requer a instalação de um app. Um atalho solicita aos demais dispositivos que liberem o fone e, em seguida, define o fone como destino de reprodução. O atalho e a automação são criados no app Atalhos colando os textos abaixo.

## 1. Obtenha o endereço do EarHop

- **Windows:** menu da bandeja → **Código do grupo…** → botão **Copiar**.
- **Android:** **Código do grupo** → **Copiar endereço do iPhone**.

O endereço segue o formato `http://192.168.0.50:47801/release?k=123456789012`. Utilize o endereço de **um** dispositivo que normalmente permanece ligado, como o notebook: ele repassa a solicitação aos demais dispositivos da mesma rede Wi-Fi.

Caso utilize Tailscale, substitua o IP pelo IP do Tailscale do dispositivo (100.x.x.x) para que o atalho funcione também fora de casa.

## 2. Crie o atalho

No app Atalhos, crie um novo atalho por descrição e cole o texto abaixo, substituindo `[ENDEREÇO DO EARHOP]` pelo endereço copiado e `[NOME DO FONE]` pelo nome do seu fone (por exemplo, "AirPods Pro de Maria"):

```
Crie um atalho chamado EarHop com exatamente estas duas ações, nesta ordem:
1. Obter conteúdo do URL [ENDEREÇO DO EARHOP] usando o método GET, sem cabeçalhos e sem corpo.
2. Definir o destino de reprodução para [NOME DO FONE].
Não adicione nenhuma outra ação, pergunta ou notificação.
```

Execute o atalho uma vez para confirmar que o fone é conectado ao iPhone.

## 3. Escolha como o atalho será executado

O iPhone não permite que um atalho detecte o início de uma reprodução, como ocorre no Windows e no Android. Por isso, há duas opções de acionamento, que podem ser usadas em conjunto.

### Opção A: automação ao abrir um app

O atalho é executado sempre que um dos apps escolhidos é aberto, **mesmo que nenhuma mídia seja reproduzida**. Exemplo: ao abrir o WhatsApp apenas para responder uma mensagem, o fone é conectado ao iPhone e a música que tocava no notebook é pausada.

Por isso, recomenda-se incluir apenas apps utilizados principalmente para ouvir ou assistir, como YouTube, Spotify, Deezer, Netflix e podcasts. Apps de mensagens e redes sociais (WhatsApp, Instagram, X) tendem a acionar trocas indesejadas.

Para criar a automação, cole o texto abaixo no app Atalhos e ajuste a lista de apps:

```
Crie uma automação pessoal que execute o atalho EarHop imediatamente, sem pedir confirmação e sem notificar, sempre que um destes apps for aberto: YouTube e Spotify.
```

### Opção B: Botão de Ação (iPhone 15 Pro ou posterior)

O fone é conectado ao iPhone somente quando você pressiona o Botão de Ação. É a opção mais previsível e evita trocas indesejadas, sendo indicada para apps de mensagens e redes sociais.

Para configurar: Ajustes → Botão de Ação → Atalho → EarHop.

### Recomendação

Utilize a automação para os apps de áudio e vídeo e o Botão de Ação para os demais casos, como ouvir um áudio do WhatsApp ou assistir a um vídeo no Instagram.

## Observações

- Se o dispositivo informado no endereço estiver desligado ou inacessível, o app Atalhos interrompe a execução com um erro. O app Atalhos não oferece uma forma de ignorar esse erro.
- Para testar o endereço, abra-o no Safari: a página deve exibir `ok`. A mensagem "codigo do grupo ausente ou errado" indica que o código no endereço não corresponde ao dos dispositivos.
