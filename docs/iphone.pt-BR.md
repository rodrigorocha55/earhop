# Configurar o iPhone

O iPhone não precisa de app. Um atalho pede aos outros aparelhos que soltem o fone e depois passa o som para o AirPods.

## 1. Instale o atalho

Abra o link no iPhone: **(link em breve)**

Ao adicionar, ele faz duas perguntas:

1. **Código do grupo**: os 12 números que aparecem em "Código do grupo" no PC (menu da bandeja) ou no app Android.
2. **Endereço do aparelho**: o IP de **um** aparelho que costuma ficar ligado, como o notebook. Ele repassa o aviso para os outros aparelhos do mesmo Wi-Fi. Se você usa Tailscale, use o IP do Tailscale (100.x.x.x) para funcionar também fora de casa.

Depois abra o atalho uma vez e confira se "Definir Destino de Reprodução" está no seu AirPods.

## 2. Deixe automático

Atalhos → **Automação** → **+** → **App** → escolha os apps de mídia (YouTube, Spotify, WhatsApp, Instagram, X…) → **É Aberto** → **Executar Imediatamente** → executar o atalho **EarHop**.

Também dá para colocar no **Botão de Ação** (iPhone 15 Pro em diante): Ajustes → Botão de Ação → Atalho → EarHop.

## Observações

- Se o aparelho do atalho estiver desligado ou fora de alcance, o Atalhos para com erro. Não há como fazer o Atalhos ignorar esse erro.
- O endereço fica assim: `http://100.83.254.67:47801/release?k=123456789012`. Dá para testar no Safari: a página deve mostrar `ok`.
