<!-- =============================================================================
EH3D-DRILLPRO
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-DRILLPRO banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-DRILLPRO
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | 🇵🇹 <b>Português</b></p>

### Uma reimplementação multiplataforma em Rust do fluxo de furação do clássico software DOS das máquinas Bungard CCD, com uma interface em modo de texto semelhante à original, em oito línguas

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.3.8-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Verificação de honestidade - o que funciona hoje:** um programa em Rust com interface de texto de 80x25 que lê ficheiros de furação Excellon `.NCD`, a tabela de ferramentas e a configuração da máquina, ordena os furos, mostra-os e executa todo o trabalho **contra um simulador** (por omissão) ou, quando o ficheiro da máquina o indica, **numa máquina real** pela porta série do computador, um adaptador USB-série ou o EH3D-NODE-BUNGARD. 630 testes correm num computador. Numa Bungard CCD MTC real foram experimentados a referência dos três eixos (Z, X e Y até aos fins de curso, com o sinal «os três em origem» da unidade de controlo confirmado em direto) e os movimentos de cada eixo; **também já foi executado nela um trabalho de furação completo**. O fuso, o aspirador, a troca de ferramenta e os passos por milímetro (só confrontados com a configuração do original) não são declarados como experimentados, nem qualquer outra coisa. Por predefinição, aparecem os ecrãs clássicos do programa MS-DOS, verificados célula a célula com o original; `--modern` inicia a interface de menus. Funcionam com teclado e rato, a janela pode ser maximizada (o ecrã ajusta-se de 640x400 a 1080p e mais), os ficheiros de configuração e de ferramentas editam-se e gravam-se nos diálogos, e o botão Sobre indica as máquinas Bungard CCD e CCD/2 (MTC e ATC suportadas). Uma versão de consola (`drillpro-console`) desenha os mesmos ecrãs num terminal, com teclado e rato e sem sistema de janelas (SSH, consola de texto, um PC antigo). Os pacotes de cada versão incluem a configuração básica, explicada linha a linha, e uma pasta `examples` desde um furo até vinte mil. O trocador de ferramenta dos modelos ATC (troca automática) funciona a partir de uma gravação do original e não foi experimentado numa máquina real.

---

> **Estado de segurança (safety) e de segurança informática:** este programa não é um sistema de segurança. Com uma ligação real (`connection` no ficheiro da máquina) **Iniciar move a máquina**: retire a ferramenta, mantenha uma mão no interruptor da máquina e tenha pronta a tecla `Esc`, que pára o trabalho e desliga os drivers dos motores (nos ecrãs clássicos, enquanto fura, o primeiro `Esc` faz pausa no fim do furo e o segundo pára). Os fins de curso são vigiados pela própria unidade de controlo da máquina (pára o eixo no seu fim de curso por si só); este software não tem paragem de emergência própria, e bytes de passo ou velocidades errados podem levar a ferramenta contra a peça ou a mesa ou fazer os motores perderem passos. A camada de protocolo recusa-se a mover o que quer que seja até ser armada, e o programa arma-a assim que se liga: uma ligação real no ficheiro da máquina é a declaração do operador de que a máquina está pronta. O protocolo assenta na gravação do programa original num emulador (os testes golden); numa máquina real, só se declaram experimentados a referência, os movimentos de cada eixo e um trabalho de furação completo. O projeto é independente: não é fabricado, apoiado nem suportado pela Bungard Elektronik, e os nomes de produtos aparecem apenas para dizer com que formatos de ficheiro e máquinas deve funcionar.

## 📋 Num relance

| | |
|---|---|
| Versão | `0.3.8` |
| Maturidade | Estrutura inicial |
| Testes | 630 |
| Tecnologias | Rust |
| Em hardware real | Sim, numa Bungard CCD MTC: a referência, os movimentos de cada eixo e um trabalho completo. Fuso, aspirador, troca de ferramenta e passos por milímetro não são declarados como experimentados. Sem ficheiro da máquina corre no simulador |

**Ir para:** [Visão geral](#-visão-geral) · [Arquitetura](#-arquitetura) · [Início rápido](#-início-rápido) · [Testes](#-testes) · [Estrutura](#-estrutura-do-repositório) · [Relacionados](#-projetos-relacionados)

## 🚦 Estado do projeto

Cada linha é uma parte deste repositório e a luz diz até onde chega hoje. É escrita com o que o repositório consegue demonstrar (testes, compilações, execuções), não com o que está previsto.

🟢 Feito e verificado · 🟡 Funciona, com limites conhecidos · 🟠 Feito a meio ou ainda por verificar · 🔴 Por fazer ou a não funcionar

| Área | Estado | O que significa aqui |
|---|---|---|
| Software | 🟡 | Um programa Rust com ecrã de texto de 80x25 lê o ficheiro de furação, a tabela de ferramentas e o ficheiro da máquina, ordena os furos e executa o trabalho inteiro num simulador, ou numa máquina real se o ficheiro da máquina o indicar. |
| Testes | 🟡 | Passam 630 testes (`cargo test --workspace`): os formatos, o planeamento do trabalho, o protocolo no simulador e os ecrãs nas oito línguas. |
| Leitores de ficheiros | 🟡 | Leem-se o ficheiro de furação `.NCD`, a tabela de ferramentas `DRILLPRO.DTD` e o ficheiro da máquina `DRILLPRO.DCF`; só com pequenos ficheiros de exemplo escritos para os testes, não com ficheiros de placas reais. |
| Protocolo da máquina | 🟠 | O protocolo de bytes da unidade de controlo foi reconstruído por engenharia inversa e o `docs/PROTOCOL.md` ainda lista partes que são hipóteses; a camada de protocolo recusa mover o que quer que seja até ser armada. |
| Interface | 🟡 | O ecrã de texto, os menus, o diálogo de ficheiros e a vista vetorial dos furos falam as oito línguas (testado); o chinês e o japonês precisam de um tipo de letra CJK no sistema. |
| Hardware real | 🟠 | Numa Bungard CCD MTC foram executados o movimento de referência dos três eixos, os movimentos de cada eixo e um trabalho de furação completo. O fuso, o aspirador, a troca de ferramenta, os passos por milímetro (só comparados com a configuração do original) e qualquer outra coisa não são declarados como experimentados. |
| Segurança de utilização | 🟡 | `Esc` (duas vezes nos ecrãs clássicos enquanto fura) pára uma descida ou o arranque do veio numa fração de segundo e um percurso longo de X/Y em cerca de um segundo, e desliga os drivers dos motores, e a própria unidade de controlo da máquina vigia os fins de curso; o software não tem paragem de emergência própria. |
| Ligação ao servidor | 🟠 | Com `connection = server` o programa envia o trabalho ao EH3D-SERVER e acompanha o progresso; este caminho só foi exercitado contra o simulador. |
| Pacotes prontos a usar | 🟡 | A primeira versão publicada traz pacotes para Windows, Linux e macOS (Apple silicon e Intel), cada um com o seu SHA-256, construídos pelo fluxo de publicação. |
| Documentação | 🟡 | README em oito idiomas, as notas do protocolo com o que ainda é hipótese e o guia do ficheiro da máquina com cada valor de afinação. |

## 🎯 Visão geral

* Os **leitores de ficheiros**: ficheiros de furação Excellon `.NCD` (com ou sem o cabeçalho `M48`, coordenadas modais, unidades imperiais de 1 mil), a tabela de ferramentas `DRILLPRO.DTD` e a configuração da máquina `DRILLPRO.DCF`.
* O **planeador do trabalho**: ordena os furos (como no ficheiro, primeiro X, primeiro Y ou caminho mais curto) e mantém-nos agrupados por ferramenta.
* A **interface**: um ecrã em modo de texto de 80x25 com cores CGA, menus, uma caixa de diálogo de ficheiros e uma vista vetorial dos furos, mostrada numa janela. Fala inglês, espanhol, italiano, alemão, francês, português, chinês e japonês: escolha o idioma no menu ou arranque com `--lang`.
* O **protocolo da máquina** (`protocol/`, crate `eh3d-drillpro-protocol`): uma biblioteca sem interface: transporte de bytes (porta série ou simulador), planeamento de movimento em milímetros com rampas de aceleração e uma barreira de segurança que recusa o movimento até ser armada.
* O **simulador**: o trabalho completo corre até ao fim sem hardware; os testes usam-no.
* As **máquinas**: as que têm uma unidade de controlo por porta série que usava o software MS-DOS 4.6: Bungard CCD MTC e CCD/2 MTC (troca de ferramenta manual; a CCD/2 tem a mesa mais pequena de 325 x 270 mm). O tamanho da mesa e as restantes constantes vêm do ficheiro de configuração da máquina. Só foi experimentado numa CCD MTC, e as saídas do eixo-árvore (broca) e da ativação do aspirador ainda não foram experimentadas. Os dois modelos ATC (CCD ATC e CCD/2 ATC, troca automática) também estão cobertos, através da barra do trocador de ferramenta do ficheiro da máquina; as trocas de ferramenta seguem uma gravação do original e não foram experimentadas numa máquina real. Os modelos XL e as máquinas posteriores têm unidade de controlo e software modernos próprios e não estão abrangidos.
* O **ficheiro da máquina** (`machine.cfg`, partilhado pelo DRILLPRO e pelo ROUTEPRO): como o trabalho chega à máquina (`demo` simulador, `rs232` a porta série do próprio computador, `usb` um adaptador USB-série ou `node` o EH3D-NODE-BUNGARD pela rede) e, um valor por linha, tudo o que foi afinado numa máquina real: velocidades e rampas de procura, o salto de calibração, os limites dos motores. Dois dos seus valores: `server_max_answer_mib` (8 por omissão, de 1 a 256) é o máximo que o programa lê de uma resposta do servidor, e `level_max_lift_mm` (2 por omissão, de 0,1 a 20) é o máximo que a correção de um mapa de alturas pode subir ou descer Z em qualquer ponto de uma rota; um mapa que peça mais é recusado. Os trabalhos executados diretamente numa máquina a partir deste computador ficam registados em `eh3d-jobs.log`, na pasta de dados, no início e no fim (`job_log`, ligado por omissão).
* Um trabalho pode ser posto em pausa: para no fim do furo ou percurso em curso, com a cabeça afastada da placa (`P` nos ecrãs de menus, `Esc` nos clássicos, onde `Cont.` continua); com `pause_spindle = stop` o fuso também para e é pedida nova confirmação antes de mover a cabeça. Um trabalho no EH3D-SERVER não pode ser pausado daqui; parar funciona a qualquer momento como antes.
* A **referência**: Z sobe até ao fim de curso, depois X e Y, e por fim um salto de calibração suave. A unidade de controlo indica «os três eixos em origem» pela linha RI, que o programa vigia; com a máquina estacionada, salta as procuras, afasta X e Y 10 mm dos fins de curso e procura-os de novo, assim vê-los chegar em direto.
* **Movimento estável**: os movimentos saem como um único fluxo contínuo cujas posições de byte levam o tempo (senão um adaptador USB entrega os bytes em rajadas), Z move-se byte a byte, e uma paragem cancela o trabalho e desliga os drivers dos motores: um movimento de Z ou o arranque do veio é cortado a meio, numa fração de segundo, e um movimento de X/Y enviado como um fluxo único termina primeiro o troço já enviado (cerca de um segundo).
* **Um plano no papel, sem máquina** (`drillpro-plan FICHEIRO.NCD [--data PASTA] [--lang CÓDIGO]`): calcula o que faria um trabalho com os mesmos furos, ferramentas, armazém e ficheiro da máquina que um início usa, e imprime os furos, as ferramentas, os passos do plano, os furos deixados de fora, até onde vai cada eixo, o tempo, as verificações do trabalho e o veredicto face ao curso. Nada é ligado nem enviado. Os planos dos ficheiros de exemplo ficam guardados em `tests/golden/` e um teste compara-os, de modo que uma alteração que mova um passo, um tempo ou uma verificação se note.
* **As opções do formulário no plano no papel e os furos furados duas vezes:** `drillpro-plan` aceita também `--sort none|x|y|special`, `--from N` e `--to N` (os vetores do ficheiro, contados a partir de 1), `--skip-tool T` (as vezes que for preciso), `--skip-duplicates`, `--per-tool` (uma linha por ferramenta com os seus furos e o percurso da broca) e `--check` (o código de saída é 1 quando o plano sai do curso da máquina). Um ficheiro que fura um furo duas vezes (a mesma ferramenta no mesmo sítio) di-lo ao ser carregado; `--skip-duplicates` (a opção de trabalho `skip_duplicates`, desligada por omissão) deixa as repetições de fora e o plano conta-as (`repeats left out`).
* **O projeto da suite (`.eh3d`)** (`src/eh3dfile.rs`): `drillpro-plan project info FILE.eh3d` mostra as camadas do trabalho (o ramo `manufacturing/`, um pacote `.eh3dproj`) e os planos guardados no projeto, e termina com o código 1 quando estão desatualizados; `drillpro-plan project plan FILE.eh3d [--layer NAME]` planeia cada camada de furação do trabalho (ou a indicada) e guarda cada plano apenas no ramo `drillpro/`, com uma cópia da camada e o conteúdo do ramo de onde veio. A janela e a versão de terminal abrem um ficheiro `.eh3d` e, quando o seu trabalho tem mais do que uma camada de furação, perguntam qual abrir em vez de tomar a primeira (`--layer NAME` responde a partir da linha de comandos, também para um arquivo ZIP com vários ficheiros de furos); o ecrã diz que camada de quantas está aberta e quais não são furadas com ela, também no fim de um trabalho numa máquina real, diz quando os planos estão desatualizados, e `Ctrl+S` guarda o plano dessa camada. Não é criado nenhum ficheiro para a máquina. Testado com ficheiros inventados, sem ecrã; nenhuma pessoa o experimentou. Quando guardar um plano removeria uma assinatura do projeto ou do seu ramo, os ecrãs perguntam primeiro, com `Não` como resposta de `Enter`, e sem acordo não escrevem nada. Um projeto que outro programa guardou depois de ter sido aberto ou escrito aqui não é substituído, mesmo que tenha sido guardado enquanto uma pergunta aguardava: os ecrãs dizem-no nas oito línguas e oferecem lê-lo novamente, guardar o plano numa cópia com outro nome ou fechar; `drillpro-plan project plan` também o recusa.
* **Códigos de saída** (`src/bin/drillpro_plan.rs`): `drillpro-plan` termina com `0` quando a execução correu bem, com `1` quando uma verificação não é superada (`--check` com um plano fora do curso, planos de um projeto desatualizados) ou o trabalho não pôde ser feito (um ficheiro que não existe ou não se consegue ler), e com `2` quando a linha de comandos foi mal utilizada (uma opção ou um comando que não existe, um valor em falta ou inválido); qual verificação falhou diz-se na mensagem, não no código. `--machines` e `--server-status` seguem os mesmos códigos: `1` quando o ficheiro da máquina não se consegue ler ou o servidor não responde, `2` quando o ficheiro da máquina não tem servidor a que perguntar.
* O **eixo-árvore**: por omissão o da própria unidade de controlo (os seus bits de latch, até 60000 rpm); com `spindle = node` no ficheiro da máquina o trabalho pede-o ao EH3D-NODE-BUNGARD (um variador de frequência nas saídas do nó, qualquer velocidade até ao máximo do nó, parado em qualquer paragem). Com um nó, os programas leem também os LED da máquina, de modo que cada eixo que chega a casa é visto em direto sem ler a linha de home a meio do fluxo.
* A **ligação ao servidor** (`connection = server` no ficheiro da máquina, com `server_address`, `server_token` e `server_machine`): em vez de conduzir ele próprio a máquina, o programa envia o trabalho ao [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER), que o planeia com as constantes da máquina, o executa através do nó da máquina e diz ao programa como vai; o programa mostra o progresso e responde aos diálogos como sempre, `Esc` pára o trabalho no servidor, e fechar o programa não o pára.
* **O que o servidor acrescenta ao ecrã de execução:** um trabalho no servidor mostra, por baixo do progresso, os excessos do fuso que o servidor limitou (quando o interruptor do fuso da máquina está em `warn`; com `reject` o servidor recusa o trabalho e diz porquê) e, se a máquina tiver o nó de uma cabeça de furação, as rotações do fuso e a sua temperatura.
* Os **arquivos de trabalho, a janela Offset e a simulação**: um trabalho pode vir empacotado num arquivo ZIP (a janela Select File entra nele e `drillpro JOB.ZIP` carrega o seu primeiro ficheiro de furação); a seta junto ao nome do ficheiro lista os padrões `*.NCD`, `*.ZIP` e `*.*`; os botões Load das janelas de ferramentas e de configuração escolhem o ficheiro a carregar; numa máquina real a janela Offset faz o home, segue cada movimento da janela e volta a fazer o home; e o trabalho simulado demora o que a máquina demoraria.
* Os **sons**: `sound_finish` e `sound_tool_change` no ficheiro da máquina são cada um off (o normal), `default` (um tom do programa) ou o caminho de um ficheiro WAV próprio; o primeiro toca quando um trabalho termina sozinho, o segundo quando a máquina pede uma ferramenta. `sound_check_ok` e `sound_check_bad` fazem o mesmo para a verificação visual da placa com a câmara da cabeça (desligados por defeito; uma voz diz que a verificação está correta ou não está correta).
* **Várias máquinas e estações**: com `connection = server`, `drillpro --machines` lista todas as máquinas do servidor, agrupadas por estação, com o que cada uma faz, o seu trabalho e os trabalhos prontos (o servidor responde por todas de uma vez), e `drillpro --machine ID` envia os trabalhos deste programa para essa máquina em vez da do ficheiro de máquina; as máquinas trabalham ao mesmo tempo, um trabalho em cada uma.
* **A ligação ao servidor é a da suite:** o programa fala com o servidor EH3D através do `eh3d-serverclient` do EH3D-COMMON, o cliente de todos os programas de máquina. Cada pedido tem um limite de tempo e novas tentativas com pausas crescentes, um pedido que cria um trabalho nunca é enviado duas vezes e as recusas do servidor são explicadas pelo seu código no idioma do sistema. O ficheiro da máquina aceita `server_timeout_s` (1 a 120, 15 por omissão), `server_retries` (0 a 5, 2 por omissão) e `server_mdns` (`off` por omissão) além de `server_address`, `server_token`, `server_machine` e `server_max_answer_mib`. `drillpro --server-status` pergunta ao servidor como está e mostra as métricas da ligação (pedidos, tentativas, latência). Um servidor escrito `https://` só é usado com o certificado guardado em `server_tls_pin`.
* **A ligação escolhida na janela Config:** uma lista pendente com as cinco formas de o trabalho chegar à máquina (o simulador, a porta série, um adaptador USB, o nó EH3D e o servidor EH3D) e, por baixo, o que cada uma precisa: uma porta, um endereço e um token, uma máquina do servidor; o que se escolhe é verificado, aplicado com OK e escrito no ficheiro de máquina sem tocar nas outras linhas.
* **Um cursor que pisca:** o cursor de um campo numérico ou de texto que se edita pisca (meio segundo ligado, meio segundo desligado), como nos ecrãs que segue.
* **Painéis com pontes e trabalhos que continuam:** um painel pode levar pontes no exterior (quantas, de que largura, onde) e um trabalho pode deixar de fora os furos já feitos, para continuar depois de uma paragem; a janela abre maximizada.
* **Uma mesa que não é plana, avisos falados e o nó da cabeça de furação:** as opções de um trabalho podem levar o mapa de alturas da mesa, e cada furo é feito à mesma profundidade na placa esteja a mesa alta ou baixa (sem mapa nada muda); o som do fim do trabalho e do pedido de ferramenta pode ser uma voz (`sound_finish = voice:es:f`) da pasta `voices` junto ao programa; e o ficheiro de máquina pode indicar o nó da cabeça de furação (`head_node`, `head_address`, `head_token`, `head_certificate`, `head_camera`) para a interface moderna.
* **O token do nó nunca viaja:** com `connection = node` o programa responde ao desafio do nó com a prova HMAC de `node_token` e sela cada ordem seguinte com uma chave da sessão e um contador, pelo que quem escuta a rede não consegue ler o token nem repetir uma ordem. Um nó cujo firmware ainda não pede a prova é recusado, a menos que o ficheiro da máquina diga `node_plain_token = on` (desligado por omissão; o token segue então em claro).
* **Um resumo antes de iniciar e uma simulação em seco:** antes de um trabalho mover uma máquina real, o plano exato é seguido no papel, como a unidade de controlo lê os passos, e uma janela mostra o que o trabalho faz, quanto demora, até onde vai cada eixo e o que parece errado no ficheiro (um trabalho minúsculo ou longe do canto, maior do que a mesa ou esticado por uma escala diferente de 1); o trabalho só começa depois de aceite. Um plano que levaria um eixo além do seu curso é recusado (`dry_run = reject`, por defeito) ou apenas assinalado (`warn`). Regulam-no `confirm_start`, `dry_run_margin_mm`, `sanity_tiny_mm` e `sanity_far_mm` do ficheiro da máquina. A medição e o resumo vêm de `eh3d-summary` em EH3D-COMMON, de modo que todos os programas dizem o mesmo.
* **Progresso por tempo e tempo restante:** a janela de um trabalho mostra que parte está feita segundo o tempo que os passos levam na máquina (as referências, os movimentos longos e as esperas pesam o que duram; nem tudo conta como um furo) e o tempo que falta; os furos feitos saem de marcas que o próprio plano traz.

### 🆚 O original e esta versão

O original é o programa fechado para MS-DOS da Bungard que comanda as máquinas CCD. Esta versão foi escrita de novo a partir de gravações do que o original faz (os seus ecrãs, os seus ficheiros e o que envia à unidade de controlo); não tem código do original. O que é igual e o que é diferente:

| Aspeto | Original (MS-DOS) | Esta versão |
|---|---|---|
| Computador | Só um PC com MS-DOS (ou um emulador) | Windows, Linux e macOS, 32 e 64 bits; uma versão de consola para SSH e PCs antigos |
| Ecrãs | Modo de texto 80x25 | Por omissão os mesmos ecrãs clássicos, verificados célula a célula com o original, com rato e uma janela que se ajusta de 640x400 a 1080p e mais; `--modern` oferece uma interface com menus e o EH3D-BUNGARD-GUI uma gráfica |
| Idiomas | O do programa | Oito: inglês, espanhol, italiano, alemão, francês, português, chinês e japonês, que se mudam no menu ou com `--lang` |
| Painéis | Cópias da placa na mesa | Cópias da placa sobre a mesa; um trabalho interrompido a meio pode continuar no furo seguinte |
| Ligação à máquina | A porta série do computador para a unidade de controlo | O simulador por omissão; numa máquina real a porta série, um adaptador USB série, o EH3D-NODE-BUNGARD pela rede ou o EH3D-SERVER, escolhido numa lista pendente da janela Config |
| Extras | Nenhum destes | Um simulador que executa um trabalho inteiro, sons para o fim do trabalho e para o pedido de ferramenta, várias máquinas ao mesmo tempo através do servidor, arquivos ZIP de trabalho, contornos DXF e Gerber, um cursor intermitente e um conjunto de testes que corre a cada alteração |
| Código e licença | Fechado, proprietário | Código aberto (GPL-3.0-or-later), escrito em Rust |
| Maturidade | Anos de uso em máquinas reais | Muito mais jovem: numa Bungard CCD MTC foram executados o percurso de referência, os movimentos de cada eixo e um trabalho de furação completo; fuso, aspirador, troca de ferramenta e passos por milímetro não são declarados como experimentados |
* **Oito línguas:** os ecrãs de texto, os menus e os diálogos falam inglês, espanhol, italiano, alemão, francês, português de Portugal, chinês e japonês, tal como as falhas redigidas pelo próprio programa (o pormenor dado pelo sistema ou pela ligação é mostrado como chega). Um ficheiro de definições que indique `pt-br` ou `fr-ca` é lido como português ou francês; um que indique uma língua que o programa tinha e já não tem arranca em inglês.

## 🧩 Papel no EH3D

O EH3D-DRILLPRO é um programa independente da família EH3D para máquinas cuja unidade de controlo precisa que o PC gere cada passo do motor. O EH3D-ROUTEPRO, o seu irmão de fresagem, reutiliza o seu protocolo, o seu ecrã e o suporte de idiomas. Para os trabalhos empacotados em arquivos ZIP usa um crate do EH3D-COMMON (`eh3d-archive`), que tem de estar ao lado para compilar; o leitor Excellon do EH3D-CORE-LIBS poderá substituir o seu mais tarde. Os ficheiros da máquina (o de furação, o HP-GL, as tabelas de ferramentas e a configuração da máquina) vêm do crate `eh3d-bungard-formats` do EH3D-COMMON, que também tem de estar ao lado.

## 🏛️ Arquitetura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitetura de EH3D-DRILLPRO: quem o usa, o que contém e de que depende" width="100%">
</p>

Como as partes deste repositório se encaixam: quem o usa, o que contém e de que depende. A imagem é desenhada a partir de `docs/architecture.json` e verificada com o código.

## 🖼️ Capturas de ecrã

<p align="center">
  <img src="images/screens/drillpro-01-main.png" alt="Ecrã principal do programa clássico" width="80%">
</p>

<p align="center"><em>O ecrã principal do programa clássico, como o desenha o programa próprio da máquina: a escala, o deslocamento e o recorte, os vetores do trabalho e os botões.</em></p>

<p align="center">
  <img src="images/screens/drillpro-02-tools.png" alt="Janela dos dados das ferramentas" width="80%">
</p>

<p align="center"><em>Os dados das ferramentas: o curso extra, o avanço e a velocidade do fuso de cada posição do trocador, e quanto cada ferramenta foi usada.</em></p>

<p align="center">
  <img src="images/screens/drillpro-03-config.png" alt="Janela dos parâmetros da máquina" width="80%">
</p>

<p align="center"><em>Os parâmetros da máquina: as coordenadas dos ficheiros, a ordenação dos furos, as velocidades, as rampas, a correção e o idioma.</em></p>

<p align="center">
  <img src="images/screens/drillpro-04-connection.png" alt="Ligação à máquina, com a lista das formas de lhe chegar" width="80%">
</p>

<p align="center"><em>A ligação à máquina: a forma escolhida na lista pendente e o que precisa (aqui o servidor EH3D).</em></p>

## 🚀 Início rápido

É preciso uma cadeia de ferramentas Rust estável.

```bash
cargo build --release --features gui
cargo test --workspace --features gui,console
cargo clippy --workspace --all-targets --features gui,console -- -D warnings
cargo fmt --all --check
python -I tools/ci_validate.py
```

Execute-o com `run.bat` (Windows) ou `./run.sh` (Linux e macOS); ambos compilam primeiro o programa, se for preciso: `run.bat [FICHEIRO.NCD] [--lang en|es|it|de|fr|pt|zh|ja] [--data DIR] [--dump]`. `--data` é a pasta com `DRILLPRO.DTD` e `DRILLPRO.DCF` (por omissão: `testdata/`) e `--dump` imprime o ecrã como texto simples. Teclas: `Alt` mais a letra realçada abre um menu, as setas movem, `Enter` aceita, `Esc` volta atrás; a barra de menus também se pode clicar. O chinês e o japonês precisam de um tipo de letra CJK entre os do sistema. `--connection FILE` indica outro ficheiro de máquina que não o predefinido (`%APPDATA%\EH3D\machine.cfg` no Windows, `~/.config/eh3d/machine.cfg` nos restantes); sem ficheiro de máquina o programa corre no simulador. `--modern` inicia a interface de menus em vez dos ecrãs clássicos. Um ficheiro de furação que não declara como estão escritos os seus números (um ficheiro de máquina sem cabeçalho, `INCH` sozinho) é recusado até se escolher um formato: `--drill-format mils|inch-2.4-tz|inch-2.4-lz|metric-3.3-tz|metric-3.3-lz`, guardado em `DRILLPRO.FMT` na pasta de dados (`ask` retira a escolha). Os ecrãs também o pedem: quando um ficheiro assim é recusado, uma janela oferece os formatos e guarda o escolhido (o Enter sozinho não escolhe nenhum), e a janela de parâmetros (`--modern`: `F` na configuração) altera-o depois.

## 🧪 Testes

A suite tem 630 testes (`cargo test --workspace`). Verificam os formatos de ficheiro (o ficheiro de furos, a tabela de ferramentas e o ficheiro da máquina, e a sua escrita de volta), o planeamento do trabalho, o protocolo no simulador (bytes, movimento, a referência dos eixos, os bits de latch, a ligação ao nó e a barreira de segurança que se recusa a mover até estar armada), os ecrãs clássicos célula a célula e os ecrãs nos oito idiomas. A CI também executa `cargo fmt --check` e `cargo clippy` com os avisos como erros, e `python -I tools/ci_validate.py` verifica o manifesto, as versões, o registo de alterações e os oito README. Uma simulação de falhas (`eh3d_drillpro_protocol::faulty`) envolve o simulador e faz a ligação falhar de propósito - uma unidade que não responde, uma linha de falha presa em alto, um fim de curso que nunca fecha, um cabo desligado a meio de uma execução, um estado que não se consegue ler e bytes perdidos com semente fixa - e os testes verificam a mensagem, a paragem e a recuperação. Não correu numa máquina real.

Autoteste para o dia em que o programa encontra a máquina: `python tools/machine_selftest.py` lê o ficheiro da máquina (`DRILLPRO.DCF`) e a tabela de ferramentas e verifica-os com o modelo (velocidades face à linha série, aceleração, tempo de arranque do fuso, velocidades das ferramentas, profundidade); `--measure` orienta uma medição com cronómetro e escreve uma proposta de ficheiro da máquina como ficheiro novo, nunca por cima do seu. Não envia nada à máquina. Os seus testes correm na CI (`python -I -m unittest discover -s tools -p "test_*.py"`). Os passos manuais estão em [docs/HARDWARE_CHECKLIST.md](docs/HARDWARE_CHECKLIST.md).

## 🏗️ Compilação e publicação

A versão está em `Cargo.toml` e em `eh3d.project.json`, e cada versão tem a sua entrada em [CHANGELOG.md](CHANGELOG.md). As versões são publicadas no GitHub.

**Pacotes já compilados:** cada versão publicada inclui um pacote para Windows (zip), Linux (tar.gz) e macOS (Apple silicon e Intel, tar.gz) com o programa, a licença e este README, cada um com o seu SHA-256 ao lado. São construídos pelo workflow `Release binaries` deste repositório. Descarregue um a partir da página de Releases; no Linux, a janela precisa de X11 ou Wayland.

## 📂 Estrutura do repositório

<p align="center">
  <img src="images/repository-structure.svg" alt="Estrutura do repositório EH3D-DRILLPRO" width="100%">
</p>

<details>
<summary>Versão em texto da árvore</summary>

```text
EH3D-DRILLPRO/
├── src/
│   ├── classic/                                 os ecrãs, diálogos e teclas clássicos do programa de MS-DOS
│   ├── job.rs runner.rs                         ordenar os furos e executar o trabalho na sua própria thread
│   ├── app.rs screen.rs textapp.rs              o ecrã de texto de 80x25 e os menus modernos
│   ├── eh3dfile.rs                              projeto .eh3d: entra o trabalho, saem planos
│   ├── i18n.rs texts.rs                         as oito línguas e os seus textos
│   ├── gui.rs console.rs bin/                   a janela, a versão de terminal e os executáveis
│   ├── server_link.rs cli.rs                    a ligação ao EH3D-SERVER e a linha de comandos
│   ├── lib.rs                                   a raiz da biblioteca
│   ├── crash.rs runlog.rs                       o registo de falhas e de trabalhos
│   ├── drill_format.rs                          o formato de um ficheiro de furos sem formato
│   ├── input_guard.rs                           os limites dos ficheiros lidos
│   ├── dryrun.rs summary.rs                     o ensaio em seco e o resumo prévio
│   ├── hold.rs progress.rs                      a pausa de um trabalho e o seu progresso
│   └── server_wire.rs work_contract.rs          os pedidos ao servidor e o seu contrato
├── protocol/src/
│   ├── safety.rs                                a barreira que impede o movimento até estar armada
│   ├── motion.rs positioner.rs                  movimento em milímetros com rampas
│   ├── execute.rs job.rs                        converter um trabalho no fluxo de bytes
│   ├── homing.rs latches.rs faulty.rs           a referência dos eixos, os bits de latch e a ligação que falha de propósito
│   ├── serial.rs node.rs nullmodem.rs           porta série, nó e simulador
│   ├── connection.rs tuning.rs                  o ficheiro da máquina e os seus valores de ajuste
│   ├── lib.rs                                   a raiz da crate do protocolo
│   ├── link_auth.rs                             a resposta ao desafio do nó
│   └── sound.rs                                 os sons de um trabalho: fim e ferramenta
├── tests/                                       formatos, planeamento, ecrãs clássicos e ecrãs em todos os idiomas
├── docs/                                        as notas do protocolo, os ecrãs clássicos, o guia de ligação e o ficheiro da máquina com todos os valores
├── testdata/                                    pequenos ficheiros de exemplo escritos para os testes
├── config/                                      a configuração básica, explicada linha a linha
├── examples/                                    exemplos, de um furo a 20000
├── tools/                                       verificação de CI, do README e ferramentas de imagens
├── images/                                      faixa, as duas imagens e as capturas de ecrã
├── .github/                                     fluxos de CI e de publicação, modelos de issues e pull requests
├── build.sh build.bat                           scripts de compilação e testes
├── run.sh run.bat                               arrancam o programa
├── eh3d.project.json                            manifesto: versão, papel, maturidade e comando de compilação
├── Cargo.toml Cargo.lock                        o pacote Rust e as suas dependências fixadas
├── rust-toolchain.toml                          a toolchain de Rust fixada
├── CHANGELOG.md                                 o que mudou em cada versão
├── AGENTS.md                                    as regras para quem altera o repositório
├── SECURITY.md SUPPORT.md                       como comunicar uma vulnerabilidade e onde perguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   como contribuir, o código de conduta e a licença
```

</details>

## 🗺️ Roteiro e limites conhecidos

**Limites conhecidos hoje**

* Numa Bungard CCD MTC foram executados a referência dos três eixos, os movimentos de cada eixo e um trabalho de furação completo. O fuso, o aspirador, a troca de ferramenta, os passos por milímetro (só verificados contra a configuração do original) e qualquer outra coisa não são declarados como experimentados.
* `docs/PROTOCOL.md` ainda lista partes do protocolo que são hipóteses; a camada de protocolo recusa-se a mover o que quer que seja até ser armada.
* Os leitores de ficheiros só foram experimentados com pequenos ficheiros de exemplo escritos para os testes, não com ficheiros de placas reais.
* A ligação ao servidor (`connection = server`) só foi exercitada contra o simulador.
* O trocador de ferramenta dos modelos ATC não foi experimentado numa máquina real; os modelos XL não estão cobertos. O chinês e o japonês precisam de um tipo de letra CJK entre os do sistema.

**A seguir**

* Verificar na máquina os passos por milímetro, o fuso, as saídas do aspirador e a troca de ferramenta.
* Experimentar os leitores de ficheiros com ficheiros de placas reais.
* Experimentar o trocador de ferramenta dos modelos ATC numa máquina real.
* Substituir o leitor de Excellon próprio pelo do [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS) quando estiver pronto.

## 🌍 Idiomas

O README e os textos existem em inglês, espanhol, francês, italiano, alemão, chinês, japonês e português europeu.

## 🔗 Projetos relacionados

* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): o irmão de fresagem; usa o protocolo, o ecrã e os idiomas deste projeto
* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): os leitores Excellon e de G-code partilhados da suite
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): o contentor de projeto e os tipos de telemetria de máquina da suite
* [EH3D-NODE-BUNGARD](https://github.com/JuanenRac/EH3D-NODE-BUNGARD): um nó ESP32-S3 (Ethernet ou Wi-Fi) que fica na caixa da máquina, envia os passos pela sua própria porta série com a temporização que um adaptador USB não consegue manter, lê os LED da máquina e comanda o variador do eixo-árvore; tem o seu próprio painel web
* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER): o centro da família EH3D: recebe os trabalhos deste programa (`connection = server`) e dos outros clientes, e executa-os na máquina através do seu nó

## 📚 Documentação

* [Notas do protocolo](docs/PROTOCOL.md): o que se sabe sobre como a unidade de controlo é comandada e o que continua a ser uma hipótese.
* [Ligação e afinação](docs/CONNECTION.md): o ficheiro da máquina, as três ligações e cada valor ([exemplo](docs/machine.cfg.example))
* [Os ecrãs clássicos](docs/CLASSIC.md): como os ecrãs do programa de MS-DOS são reproduzidos e verificados
* [Registo de alterações](CHANGELOG.md)
* [Âmbito](docs/SCOPE.md): para que serve o programa, o que não fará e o que nunca decide.
* [Requisitos](docs/REQUIREMENTS.md): o registo das capacidades, o estado de cada uma e o teste que a mostra.
* [Estado](docs/STATUS.md): o que existe, o que falta e o que continua em aberto.
* [Ainda não](docs/NOT_YET.md): boas ideias que ficam fora desta versão.
* [Avisos de terceiros](docs/THIRD_PARTY_NOTICES): os crates com que o programa é compilado, as suas licenças e os seus avisos de direitos de autor.
* [Regras para alterar o repositório](AGENTS.md): as regras para quem altera o repositório.

## 🤝 Contribuir e comunidade

* Antes de uma pull request execute `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --features gui,console -- -D warnings`, `cargo test --workspace` e `python -I tools/ci_validate.py`: tudo tem de passar. Consulte [CONTRIBUTING.md](CONTRIBUTING.md) e o [código de conduta](CODE_OF_CONDUCT.md).
* O README existe em oito idiomas: uma alteração ao texto faz-se nos oito ficheiros, e as duas imagens são desenhadas a partir de `docs/architecture.json` e `docs/structure.json` com `tools/make_architecture.py` e `tools/make_structure.py`.
* Não descreva como a funcionar numa máquina o que só foi experimentado no simulador.
* Comunique uma vulnerabilidade em privado: [SECURITY.md](SECURITY.md). Perguntas, ideias e relatórios: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENÇA

Software: GPL-3.0-or-later. Ver [LICENSE](LICENSE). Os projetos de hardware da suite usam a CERN OHL-S.
