# Configuração do iPhone

O iPhone não requer a instalação de um app. Um atalho solicita aos demais dispositivos que liberem o fone e, em seguida, define o AirPods como destino de reprodução.

## 1. Instalação do atalho

Abra o link no iPhone: **(link em breve)**

Durante a instalação, o atalho solicita duas informações:

1. **Código do grupo**: os 12 dígitos exibidos em "Código do grupo" no computador (menu da bandeja) ou no app Android.
2. **Endereço do dispositivo**: o IP de **um** dispositivo que normalmente permanece ligado, como o notebook. Ele repassa a solicitação aos demais dispositivos da mesma rede Wi-Fi. Caso utilize Tailscale, informe o IP do Tailscale (100.x.x.x) para que o atalho funcione também fora de casa.

Em seguida, abra o atalho e verifique se a ação "Definir Destino de Reprodução" está configurada com o seu AirPods.

## 2. Execução automática

No app Atalhos, acesse **Automação** → **+** → **App** → selecione os apps de mídia (YouTube, Spotify, WhatsApp, Instagram, X etc.) → **É Aberto** → **Executar Imediatamente** → atalho **EarHop**.

Também é possível associar o atalho ao **Botão de Ação** (iPhone 15 Pro ou posterior): Ajustes → Botão de Ação → Atalho → EarHop.

## Observações

- Se o dispositivo configurado no atalho estiver desligado ou inacessível, o app Atalhos interrompe a execução com um erro. O app Atalhos não oferece uma forma de ignorar esse erro.
- O endereço segue o formato `http://100.83.254.67:47801/release?k=123456789012`. Para testá-lo, abra-o no Safari: a página deve exibir `ok`.
