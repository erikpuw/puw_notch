<p align="center">
  <img src="assets/puw_1024.png" width="96" alt="Ícone do PUW Notch">
</p>

<h1 align="center">PUW Notch</h1>

<p align="center"><b>Um notch estilo Dynamic Island para Windows.</b></p>

<p align="center">
  Música, tarefas, notificações, clima, calendário e um pequeno robô no topo da tela.<br>
  Grátis, código aberto e escrito em Rust.
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.es.md">Español</a> · <b>Português</b> · <a href="README.de.md">Deutsch</a> · <a href="README.ru.md">Русский</a> · <a href="README.fr.md">Français</a> · <a href="https://github.com/erikpuw/puw_notch/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puw_notch?label=%C3%9Altima%20vers%C3%A3o" alt="Última versão" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.gif" width="100%" alt="Duas áreas de trabalho lado a lado, com vidro fosco à esquerda e desligado à direita: o notch abre ao passar o mouse e percorre suas dez páginas"></p>

<p align="center"><sub>O mesmo notch, dois estilos: vidro fosco (padrão) à esquerda e preto sólido à direita. Troque em Ajustes > Visual.</sub></p>

> Baixe o PUW Notch apenas neste repositório ([github.com/erikpuw/puw_notch](https://github.com/erikpuw/puw_notch)) em [Releases](https://github.com/erikpuw/puw_notch/releases). Cópias de outros sites podem ter sido alteradas.

[Instalar](#instalar) · [Vidro](#vidro) · [O que ele faz](#o-que-ele-faz) · [Dez páginas](#dez-páginas) · [Memória e CPU](#memória-e-cpu) · [Conectar apps IA](#conectar-apps-ia-opcional) · [Compilar](#compilar)

## Instalar

Baixe `puw-notch-setup-*-x64.exe` (~1,2 MB) na [última versão](https://github.com/erikpuw/puw_notch/releases/latest) e execute. Se o PUW Notch já estiver aberto, feche antes clicando com o botão direito no ícone da bandeja e escolhendo Sair.

<details>
<summary>O Windows mostra um aviso na primeira vez?</summary>

O app ainda não tem assinatura digital, então o Windows pode pedir confirmação antes de abrir:

- SmartScreen ("O Windows protegeu seu PC"): clique em Mais informações e depois em Executar assim mesmo.
- Arquivo marcado como baixado: clique com o botão direito, abra Propriedades, marque Desbloquear e clique em OK.
- Controle Inteligente de Aplicativos (Windows 11 mostra "App bloqueado"): o Windows não aceita exceções por app aqui, então o PUW Notch só roda com essa função desligada (Configurações > Privacidade e segurança > Segurança do Windows > Controle de aplicativos e navegador > Configurações de Controle Inteligente de Aplicativos). Desligar reduz a proteção geral do PC, avalie antes de mudar. Uma build compilada por você também não tem assinatura e pode receber o mesmo bloqueio.

</details>

## Vidro

O notch deixa a área de trabalho aparecer por trás. O vidro fosco desfoca o fundo, enquanto o Liquid Glass também curva a imagem nas bordas como uma lente.

<p align="center"><img src="assets/readme/glass.gif" width="100%" alt="Close do canto do notch: formas atrás ficam suaves sob vidro fosco à esquerda e se curvam na borda com Liquid Glass à direita"></p>

Escolha um estilo em Ajustes > Visual. O vidro fosco já vem ativo em três tons (Windows, Claro ou Escuro). Também existe a opção Plano, que mantém o desfoque sem borda.

<table>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-raised.png" alt="Canto do vidro elevado com borda clara fina"><br><b>Elevado (padrão)</b><br>Vidro fosco com uma fina borda de luz ao redor.</td>
<td width="50%" valign="top"><img src="assets/readme/look-black.png" alt="Canto do notch preto sólido sem vidro"><br><b>Preto sólido</b><br>Vidro desligado. O painel fica preto sobre qualquer papel de parede.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-liquid-glass.png" alt="Canto do Liquid Glass curvando o que fica atrás da borda"><br><b>Liquid Glass</b><br>A borda curva o que passa atrás dela. Alguns gravadores de tela não capturam esse efeito.</td>
<td width="50%" valign="top"><img src="assets/readme/look-pill.png" alt="Canto da pílula flutuando abaixo da borda superior"><br><b>Estilo pílula</b><br>Flutua abaixo do topo com quatro cantos arredondados, com ou sem vidro. Notch continua sendo o padrão.</td>
</tr>
</table>

## O que ele faz

A coluna esquerda mostra o vidro ligado e a direita desligado. Tudo funciona igual nos dois modos.

<table>
<tr><th>Com vidro (padrão)</th><th>Sem vidro</th></tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/banners.gif" alt="Banners de mensagem, dispositivos Bluetooth e Wi-Fi"><br><b>Banners</b><br>Mostra notificações do Windows, volume, brilho, microfone, Caps/Num Lock, bateria, USB, Wi-Fi, Bluetooth e modo avião. Vários avisos entram em fila e aparecem um por vez.</td>
<td width="50%" valign="top"><img src="assets/readme/approve.gif" alt="Pedido de permissão respondido com um clique em Permitir"><br><b>Aprovar no notch</b><br>Responda pedidos de permissão do Claude, Codex e Antigravity direto com Permitir ou Negar. Exige uma <a href="#conectar-apps-ia-opcional">configuração única</a>.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/bubble.gif" alt="Bolha com minutos de foco, depois gota de água e boneco caminhando"><br><b>Bolha</b><br>Se separa ao lado do notch para mostrar minutos de Foco, lembrete de água ou hora de levantar. Clique para abrir a página direto.</td>
<td width="50%" valign="top"><img src="assets/readme/live-tasks.gif" alt="Download preenche um anel na bolha e depois um banner avisa que terminou"><br><b>Tarefas ao vivo</b><br>Acompanha cópias de arquivos, downloads e builds. Vem desligado por padrão; veja <a href="#tarefas-ao-vivo">como ligar</a>.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/localsend.gif" alt="Imagem solta no notch e enviada para um celular"><br><b>LocalSend</b><br>Solte um arquivo no notch e escolha um celular ou PC no mesmo Wi-Fi para enviar. Funciona com <a href="https://localsend.org">LocalSend</a>.</td>
<td width="50%" valign="top"><img src="assets/readme/robot.gif" alt="O robô olha ao redor, inclina a cabeça e depois fica feliz"><br><b>Robô</b><br>Após 30 segundos parado sem música, um robô troca de lugar com o relógio. Ele fica feliz com bateria cheia e triste com carga baixa.</td>
</tr>
</table>

Outros detalhes:

- O notch encolhe quando cobre texto embaixo e se esconde sozinho em jogos ou vídeos em tela cheia.
- Clique no ícone da bandeja para abrir Ajustes, ou botão direito para Ajustes, Sobre e Sair. As mudanças valem na hora e salvam sozinhas.
- A interface tem suporte a vietnamita, inglês, chinês simplificado, japonês, coreano, tailandês, espanhol, português, alemão, russo e francês. Escolha em Ajustes > Sistema > Idioma. O instalador tem os mesmos onze idiomas no menu do canto superior direito. As imagens desta página mostram a interface em inglês.
- Ativar Iniciar com Windows pede permissão de administrador uma única vez.

## Dez páginas

Troque de página com ‹ ›, ou passe o mouse nos pontos para escolher um ícone. Páginas ocultas em Ajustes param de rodar completamente.

<p align="center"><img src="assets/readme/pages.png" width="100%" alt="As dez páginas, cinco com vidro e cinco sem vidro: Música, Notas, Tarefas, Foco, Notificações, Saúde, Clima, Calendário, Limites, LocalSend"></p>

| Página | O que faz |
|---|---|
| Música | Capa, letra sincronizada, controles e barra de tempo para mídia do Windows, iTunes e foobar2000. O fundo combina com as cores da capa. |
| Notas | Notas e compromissos numa só lista (ex.: "Ligar 20:00" ou "Dentista 28/10 14:30"). Itens atrasados ficam vermelhos; clique em ⚙ para ajustar o aviso. |
| Tarefas | Tarefas semanais, mensais ou trimestrais com faixa da semana. Na hora certa surge um cartão no centro para marcar Feito ou Adiar. |
| Foco | Ciclo Pomodoro (4 rodadas de 25 minutos mais pausas) numa faixa só. Com o timer rodando, a bolha mostra os minutos restantes. |
| Notificações | Lista cerca de 30 notificações recentes do Windows; clique para abrir o app. "Limpar tudo" só esconde dentro do notch. |
| Saúde | Lembretes de água e pausa para levantar na bolha. Clique no botão redondo para registrar ou abra ⚙ para mudar o intervalo. |
| Clima | Digite uma cidade uma vez para ver temperatura, curva de 5 horários, umidade, vento (°C \| °F) e trajeto do sol ou da lua. |
| Calendário | Grade mensal começando na segunda, com alternância Solar \| Lunar nas regiões que usam calendário lunar. |
| Limites | Mostra limites de 5 horas e semanais de Claude, Codex e Antigravity (só apps instalados) e avisa em 80% e 95%. |
| LocalSend | Envie e receba fotos, arquivos ou texto com aparelhos no mesmo Wi-Fi via [LocalSend](https://localsend.org). O recebimento fica desligado até abrir esta página. |

A página Limites só lê dados locais no seu PC e não envia nada pela rede.

## Memória e CPU

| Estado | RAM | CPU |
|---|---|---|
| Notch em repouso | 7,3 MB | 0% |
| Música tocando, pílula fechada | 14,5 MB | 0,4% |
| Página de música aberta com aurora | 21,6 MB | 0,5% |

Medido no Gerenciador de Tarefas em uma máquina; os valores reais variam conforme o PC.

<details>
<summary>Capturas do Gerenciador de Tarefas</summary>

![Em repouso](assets/screenshots/task-manager.png)<br>
![Música tocando](assets/screenshots/task-manager-music-pill.png)<br>
![Página de música aberta](assets/screenshots/task-manager-music-page.png)

</details>

## Tarefas ao vivo

Ative em Ajustes > Recursos > Atividades ao vivo (desligado por padrão). Enquanto roda, a bolha mostra um anel de progresso e avisa ao concluir:

- Explorer: acompanha cópias, movimentos, exclusões e extrações com porcentagem.
- Downloads: observa a pasta Downloads do Windows além de Edge, Chrome e Brave. Clique no aviso final para abrir a pasta.
- Builds: acompanha compilações no terminal e avisa sucesso ou erro ao terminar.

## Conectar apps IA (opcional)

Abra Ajustes > Recursos > Conectar apps IA e ligue a chave para Claude Code / Desktop, Codex ou Antigravity.

- O notch faz backup da sua configuração antes de adicionar o gancho, e ao desligar remove apenas o que adicionou.
- No Codex, abra o Codex depois de ativar e rode `/hooks` uma vez para confiar.
- Os limites de uso dos três apps são lidos sozinhos, sem precisar ligar nada.
- Os banners de aprovação mostram um resumo simples do que o app quer fazer (rodar comando, editar ou ler arquivos, abrir a web ou chamar ferramenta). Se não responder a tempo ou fechar o notch, o app pergunta na própria janela.

<details>
<summary>Configuração manual (avançado)</summary>

Copie `puw-notch-approve.ps1` (e `puw-notch-statusline.ps1` para Claude Code no terminal) de `tools/` para `~/.claude/`, e atualize o arquivo certo (troque `<name>` pelo seu usuário do Windows):

- Claude (`~/.claude/settings.json`):
```json
"statusLine": { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-statusline.ps1" },
"hooks": {
  "PermissionRequest": [
    { "matcher": "*", "hooks": [ { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-approve.ps1", "timeout": 60 } ] }
  ]
}
```
- Codex (`~/.codex/hooks.json`): passe `-App Codex`.
- Antigravity (`~/.gemini/config/hooks.json`): adicione `PreToolUse` com `matcher: "run_command"` e `-App Antigravity`.

</details>

## Compilar

```bash
cargo build --release
target/release/puw_notch.exe

# Gerar o instalador em dist/
powershell -ExecutionPolicy Bypass -File tools/build-dist.ps1
# -> dist/puw-notch-setup-v<ver>-x64.exe
```

Rode os testes com `cargo test`. As configurações ficam em `%APPDATA%\PuwNotch\`, junto com `notch.log`.

As notificações vêm da central do Windows, então deixe as notificações do Windows ligadas. Se não quiser alertas no canto, ative Não incomodar em Configurações > Sistema > Notificações; o notch continua mostrando tudo.

## Créditos

Os dados do clima vêm de [Open-Meteo](https://open-meteo.com) (CC BY 4.0) e [wttr.in](https://wttr.in). Os ícones de clima e bateria são de [Lucide](https://lucide.dev) (ISC), e os dos banners são de [Tabler Icons](https://tabler.io/icons) (MIT). PUW Notch usa a [Licença MIT](LICENSE).

As imagens desta página são geradas a partir do layout real do app com dados de exemplo.

## Colaboradores

Obrigado a todos que ajudam a melhorar o PUW Notch.

<a href="https://github.com/erikpuw/puw_notch/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=erikpuw/puw_notch" alt="Colaboradores" />
</a>

## Apoio

Se o PUW Notch for útil, você pode me pagar um café em [paypal.me/erikpuw](https://paypal.me/erikpuw).
