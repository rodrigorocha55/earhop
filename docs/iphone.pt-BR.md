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

## 3. Crie a automação

Ainda no app Atalhos, cole o texto abaixo para criar a automação. Ajuste a lista de apps, se desejar:

```
Crie uma automação pessoal que execute o atalho EarHop imediatamente, sem pedir confirmação e sem notificar, sempre que um destes apps for aberto: YouTube, Spotify, WhatsApp, Instagram e X.
```

Também é possível associar o atalho ao **Botão de Ação** (iPhone 15 Pro ou posterior): Ajustes → Botão de Ação → Atalho → EarHop.

## Observações

- Se o dispositivo informado no endereço estiver desligado ou inacessível, o app Atalhos interrompe a execução com um erro. O app Atalhos não oferece uma forma de ignorar esse erro.
- Para testar o endereço, abra-o no Safari: a página deve exibir `ok`. A mensagem "codigo do grupo ausente ou errado" indica que o código no endereço não corresponde ao dos dispositivos.
