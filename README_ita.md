<!-- =============================================================================
EH3D-DRILLPRO
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-DRILLPRO banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-DRILLPRO
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | 🇮🇹 <b>Italiano</b> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Una reimplementazione multipiattaforma in Rust del flusso di foratura del classico software DOS per le macchine Bungard CCD, con un'interfaccia in modalità testo simile all'originale in otto lingue

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.3.8-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Verifica di onestà - cosa funziona oggi:** un programma Rust con interfaccia testuale 80x25 che legge i file di foratura Excellon `.NCD`, la tabella utensili e la configurazione della macchina, ordina i fori, li mostra ed esegue tutto il lavoro **contro un simulatore** (predefinito) oppure, quando il file della macchina lo indica, **su una macchina reale** tramite la porta seriale del computer, un adattatore USB-seriale o l'EH3D-NODE-BUNGARD. 637 test girano su un computer. Su una Bungard CCD MTC reale sono stati provati il riferimento dei tre assi (Z, X e Y fino ai finecorsa, con il segnale «tutti e tre a casa» dell'unità di controllo confermato in diretta) e i movimenti di ogni asse; **vi è stato eseguito anche un lavoro di foratura completo**. Il mandrino, l'aspiratore, il cambio utensile e i passi per millimetro (verificati solo rispetto alla configurazione dell'originale) non sono dichiarati provati, né lo è altro. Per impostazione predefinita si vedono le schermate classiche del programma MS-DOS, verificate cella per cella con l'originale; `--modern` avvia l'interfaccia a menu. Si usano con tastiera e mouse, la finestra si può ingrandire (lo schermo scala da 640x400 a 1080p e oltre), i file di configurazione e degli utensili si modificano e si salvano dalle finestre, e il pulsante Info elenca le macchine Bungard CCD e CCD/2 (MTC e ATC supportate). Una versione console (`drillpro-console`) disegna le stesse schermate in un terminale, con tastiera e mouse e senza sistema a finestre (SSH, console di testo, un PC vecchio). I pacchetti di ogni versione includono la configurazione base, spiegata riga per riga, e una cartella `examples` da un foro a ventimila. Il cambio utensile dei modelli ATC (cambio automatico) funziona da una registrazione dell'originale e non ha girato su una macchina reale.

---

> **Stato di sicurezza funzionale e informatica:** questo programma non è un sistema di sicurezza. Con una connessione reale (`connection` nel file della macchina) **Avvia muove la macchina**: togli l'utensile, tieni una mano sull'interruttore della macchina e sii pronto a premere `Esc`, che ferma il lavoro e spegne i driver dei motori (nelle schermate classiche, mentre fora, il primo `Esc` mette in pausa alla fine del foro e il secondo ferma). I finecorsa sono sorvegliati dall'unità di controllo della macchina stessa (ferma un asse al suo finecorsa da sola); questo software non ha un arresto di emergenza proprio, e byte di passo o velocità sbagliati possono portare l'utensile contro il pezzo o il piano o far perdere passi ai motori. Il livello di protocollo si rifiuta di muovere qualsiasi cosa finché non è stato armato, e il programma lo arma appena si connette: una connessione reale nel file della macchina è la dichiarazione dell'operatore che la macchina è pronta. Il protocollo si basa sulla registrazione del programma originale in un emulatore (i test golden); su una macchina reale sono dichiarati provati solo il riferimento, i movimenti di ogni asse e un lavoro di foratura completo. Il progetto è indipendente: non è prodotto, approvato né supportato da Bungard Elektronik, e i nomi dei prodotti compaiono solo per dire con quali formati di file e macchine deve funzionare.

## 📋 In breve

| | |
|---|---|
| Versione | `0.3.8` |
| Maturità | Impalcatura |
| Test | 637 |
| Stack tecnologico | Rust |
| Su hardware reale | Sì, su una Bungard CCD MTC: il riferimento, i movimenti di ogni asse e un lavoro completo. Mandrino, aspiratore, cambio utensile e passi per millimetro non sono dichiarati provati. Senza file della macchina gira sul simulatore |

**Vai a:** [Panoramica](#-panoramica) · [Architettura](#-architettura) · [Avvio rapido](#-avvio-rapido) · [Test](#-test) · [Struttura](#-struttura-del-repository) · [Correlati](#-progetti-correlati)

## 🚦 Stato del progetto

Ogni riga è una parte di questo repository e il semaforo dice a che punto è oggi. È scritta in base a ciò che il repository può mostrare (test, compilazioni, esecuzioni), non a ciò che è previsto.

🟢 Fatto e verificato · 🟡 Funziona, con limiti noti · 🟠 Fatto a metà o non ancora verificato · 🔴 Non fatto o non funzionante

| Area | Stato | Cosa significa qui |
|---|---|---|
| Software | 🟡 | Un programma Rust con schermo di testo 80x25 legge il file di foratura, la tabella utensili e il file della macchina, ordina i fori ed esegue l'intero lavoro su un simulatore, o su una macchina reale se il file della macchina lo indica. |
| Test | 🟡 | 637 test passano (`cargo test --workspace`): i formati, la pianificazione del lavoro, il protocollo sul simulatore e le schermate in tutte e otto le lingue. |
| Lettori di file | 🟡 | Il file di foratura `.NCD`, la tabella utensili `DRILLPRO.DTD` e il file della macchina `DRILLPRO.DCF` vengono letti; solo con piccoli file di esempio scritti per i test, non con file di schede reali. |
| Protocollo della macchina | 🟠 | Il protocollo di byte dell'unità di controllo è stato ricostruito per ingegneria inversa e `docs/PROTOCOL.md` elenca ancora parti che sono ipotesi; il livello di protocollo si rifiuta di muovere qualsiasi cosa finché non è armato. |
| Interfaccia | 🟡 | Lo schermo di testo, i menu, la finestra dei file e la vista vettoriale dei fori parlano tutte e otto le lingue (testato); cinese e giapponese richiedono un font CJK nel sistema. |
| Hardware reale | 🟠 | Su una Bungard CCD MTC sono stati eseguiti la corsa di riferimento dei tre assi, i movimenti di ogni asse e un intero lavoro di foratura. Mandrino, aspiratore, cambio utensile, passi per millimetro (confrontati solo con la configurazione dell'originale) e qualsiasi altra cosa non sono dichiarati provati. |
| Sicurezza d'uso | 🟡 | `Esc` (due volte nelle schermate classiche mentre fora) ferma una discesa o l'avvio del mandrino in una frazione di secondo e uno spostamento lungo di X/Y in circa un secondo, e spegne i driver dei motori, e l'unità di controllo della macchina sorveglia i finecorsa; il software non ha un arresto di emergenza proprio. |
| Connessione al server | 🟠 | Con `connection = server` il programma invia il lavoro a EH3D-SERVER e ne segue l'avanzamento; questo percorso è stato provato solo sul simulatore. |
| Pacchetti pronti | 🟡 | La prima pubblicazione contiene pacchetti per Windows, Linux e macOS (Apple silicon e Intel), ciascuno con il suo SHA-256, costruiti dal workflow di rilascio. |
| Documentazione | 🟡 | README in otto lingue, le note sul protocollo con ciò che è ancora ipotesi e la guida al file della macchina con ogni valore di taratura. |

## 🎯 Panoramica

* I **lettori di file**: file di foratura Excellon `.NCD` (con o senza l'intestazione `M48`, coordinate modali, unità imperiali da 1 mil), la tabella degli utensili `DRILLPRO.DTD` e la configurazione della macchina `DRILLPRO.DCF`.
* Il **pianificatore del lavoro**: ordina i fori (come nel file, prima X, prima Y o percorso più breve) e li tiene raggruppati per utensile.
* L'**interfaccia**: uno schermo in modalità testo 80x25 con i colori CGA, menu, una finestra di dialogo dei file e una vista vettoriale dei fori, mostrata in una finestra. Parla inglese, spagnolo, italiano, tedesco, francese, portoghese, cinese e giapponese: scegli la lingua dal menu o avvia con `--lang`.
* Il **protocollo della macchina** (`protocol/`, crate `eh3d-drillpro-protocol`): una libreria senza interfaccia: trasporto di byte (porta seriale o simulatore), pianificazione del movimento in millimetri con rampe di accelerazione e un blocco di sicurezza che rifiuta il movimento finché non è armato.
* Il **simulatore**: l'intero lavoro viene eseguito fino alla fine senza hardware; i test lo usano.
* Le **macchine**: quelle con unità di controllo su porta seriale che usava il software DOS 4.6: Bungard CCD MTC e CCD/2 MTC (cambio utensile manuale; la CCD/2 ha la tavola più piccola di 325 x 270 mm). La dimensione della tavola e le altre costanti vengono dal file di configurazione della macchina. È stato provato solo su una CCD MTC, e le uscite del mandrino e dell'attivazione dell'aspirapolvere non sono ancora state provate. Anche i due modelli ATC (CCD ATC e CCD/2 ATC, cambio automatico) sono coperti, tramite la barra del cambio utensile nel file della macchina; i cambi utensile seguono una registrazione dell'originale e non hanno girato su una macchina reale. I modelli XL e le macchine successive hanno unità di controllo e software moderni propri e non sono coperti.
* Il **file della macchina** (`machine.cfg`, condiviso da DRILLPRO e ROUTEPRO): come il lavoro raggiunge la macchina (`demo` simulatore, `rs232` la porta seriale del computer stesso, `usb` un adattatore USB-seriale o `node` l'EH3D-NODE-BUNGARD in rete) e, un valore per riga, tutto ciò che è stato messo a punto su una macchina reale: velocità e rampe di ricerca, il salto di calibrazione, i limiti dei motori. Due dei suoi valori: `server_max_answer_mib` (8 per impostazione predefinita, da 1 a 256) è il massimo che il programma legge da una risposta del server, e `level_max_lift_mm` (2 per impostazione predefinita, da 0,1 a 20) è il massimo di cui la correzione di una mappa delle altezze può alzare o abbassare Z in un punto di un percorso; una mappa che chiede di più viene rifiutata. I lavori eseguiti direttamente su una macchina da questo computer vengono annotati in `eh3d-jobs.log` della cartella dei dati, all'inizio e alla fine (`job_log`, attivo per impostazione predefinita).
* Un lavoro può essere messo in pausa: si ferma alla fine del foro o del tratto in corso, con la testa libera dalla scheda (`P` nelle schermate a menu, `Esc` in quelle classiche, dove `Cont.` riprende); con `pause_spindle = stop` si ferma anche il mandrino e prima di muovere la testa viene chiesta un'altra conferma. Un lavoro su EH3D-SERVER non si può mettere in pausa da qui; l'arresto funziona in ogni momento come prima.
* Il **riferimento**: Z sale fino al finecorsa, poi X e Y, poi un salto di calibrazione morbido. L'unità di controllo segnala «tutti e tre gli assi a casa» sulla linea RI, che il programma sorveglia; con la macchina parcheggiata salta le ricerche, allontana X e Y di 10 mm dai finecorsa e li cerca di nuovo, così li vede arrivare in diretta.
* **Movimento regolare**: i movimenti escono come un unico flusso continuo le cui posizioni di byte portano il tempo (altrimenti un adattatore USB consegna i byte a raffiche), Z si muove byte per byte, e un arresto annulla il lavoro e spegne i driver dei motori: un movimento di Z o l'avvio del mandrino viene interrotto a metà, in una frazione di secondo, e un movimento X/Y inviato come unico flusso termina prima il tratto già inviato (circa un secondo).
* **Un piano sulla carta, senza macchina** (`drillpro-plan FILE.NCD [--data CARTELLA] [--lang CODICE]`): calcola cosa farebbe un lavoro con gli stessi fori, utensili, magazzino e file della macchina che usa un avvio, e stampa i fori, gli utensili, i passi del piano, i fori lasciati fuori, fin dove arriva ogni asse, il tempo, i controlli del lavoro e il verdetto rispetto alla corsa. Non si collega né si invia nulla. I piani dei file di esempio sono salvati in `tests/golden/` e confrontati da un test, così una modifica che sposta un passo, un tempo o un controllo si nota.
* **Le opzioni del modulo nel piano sulla carta e i fori forati due volte:** `drillpro-plan` accetta anche `--sort none|x|y|special`, `--from N` e `--to N` (i vettori del file, contati da 1), `--skip-tool T` (quante volte serve), `--skip-duplicates`, `--per-tool` (una riga per utensile con i suoi fori e il percorso della punta) e `--check` (il codice di uscita è 1 quando il piano esce dalla corsa della macchina). Un file che fora un foro due volte (lo stesso utensile nello stesso punto) lo dice al caricamento; `--skip-duplicates` (l'opzione di lavoro `skip_duplicates`, spenta per impostazione predefinita) omette le ripetizioni e il piano le conta (`repeats left out`).
* **Il progetto della suite (`.eh3d`)** (`src/eh3dfile.rs`): `drillpro-plan project info FILE.eh3d` mostra i livelli del lavoro (il ramo `manufacturing/`, un pacchetto `.eh3dproj`) e i piani conservati nel progetto, e termina con il codice 1 quando sono superati; `drillpro-plan project plan FILE.eh3d [--layer NAME]` pianifica ogni livello di foratura del lavoro (o quello indicato) e conserva ogni piano solo nel ramo `drillpro/`, con una copia del livello e il contenuto del ramo da cui proviene. La finestra e la versione da terminale aprono un file `.eh3d` e, quando il suo lavoro ha più di un livello di foratura, chiedono quale aprire invece di prendere il primo (`--layer NAME` risponde dalla riga di comando, anche per un archivio ZIP con più file di foratura); la schermata dice quale livello di quanti è aperto e quali non vengono forati con esso, anche alla fine di un lavoro su una macchina reale, dice quando i piani sono superati, e `Ctrl+S` conserva il piano di quel livello. Non viene creato alcun file per la macchina. Provato con file inventati, senza schermo; nessuna persona lo ha provato. Quando il salvataggio di un piano toglierebbe una firma del progetto o del suo ramo, le schermate chiedono prima, con `No` come risposta di `Invio`, e senza consenso non scrivono nulla. Un progetto che un altro programma ha salvato da quando è stato aperto o scritto qui non viene sovrascritto, neanche se è stato salvato mentre una domanda attendeva: le schermate lo dicono nelle otto lingue e offrono di rileggerlo, di tenere il piano in una copia con un altro nome o di chiudere; anche `drillpro-plan project plan` lo rifiuta.
* **Codici di uscita** (`src/bin/drillpro_plan.rs`): `drillpro-plan` termina con `0` quando l'esecuzione è andata bene, con `1` quando una verifica non è superata (`--check` con un piano fuori dalla corsa, piani di un progetto superati) o il lavoro non ha potuto essere fatto (un file che non c'è o non si può leggere), e con `2` quando la riga di comando è stata usata male (un'opzione o un comando che non esiste, un valore mancante o non valido); quale verifica è fallita lo dice il messaggio, non il codice. `--machines` e `--server-status` seguono gli stessi codici: `1` quando il file della macchina non si può leggere o il server non risponde, `2` quando il file della macchina non ha un server da interrogare.
* Il **mandrino**: per impostazione predefinita quello dell'unità di controllo stessa (i suoi bit di latch, fino a 60000 giri/min); con `spindle = node` nel file della macchina il lavoro lo chiede invece all'EH3D-NODE-BUNGARD (un variatore di frequenza sulle uscite del nodo, qualsiasi velocità fino al massimo del nodo, fermato a ogni arresto). Con un nodo i programmi leggono anche le spie della macchina, così ogni asse che arriva a casa si vede in diretta senza leggere la linea di home in mezzo al flusso.
* La **connessione al server** (`connection = server` nel file della macchina, con `server_address`, `server_token` e `server_machine`): invece di guidare lui stesso la macchina, il programma invia il lavoro all'[EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER), che lo pianifica con le costanti della macchina, lo esegue tramite il nodo della macchina e dice al programma come procede; il programma mostra l'avanzamento e risponde ai dialoghi come sempre, `Esc` ferma il lavoro sul server, e chiudere il programma non lo ferma.
* **Cosa aggiunge il server alla schermata di esecuzione:** un lavoro sul server mostra, sotto l'avanzamento, i superamenti del mandrino che il server ha limitato (quando l'interruttore del mandrino della macchina è su `warn`; con `reject` il server rifiuta il lavoro e dice perché) e, se la macchina ha il nodo di una testa di foratura, i giri del mandrino e la sua temperatura.
* Gli **archivi di lavoro, la finestra Offset e la simulazione**: un lavoro può essere impacchettato in un archivio ZIP (la finestra Select File vi entra e `drillpro JOB.ZIP` carica il suo primo file di foratura); la freccia accanto al nome del file elenca i modelli `*.NCD`, `*.ZIP` e `*.*`; i pulsanti Load delle finestre degli utensili e della configurazione scelgono il file da caricare; su una macchina vera la finestra Offset la porta a casa, segue ogni movimento della finestra e la riporta a casa; e il lavoro simulato dura quanto durerebbe sulla macchina.
* I **suoni**: `sound_finish` e `sound_tool_change` nel file della macchina sono ciascuno off (il predefinito), `default` (un tono del programma) o il percorso di un file WAV proprio; il primo suona quando un lavoro finisce da solo, il secondo quando la macchina chiede un utensile. `sound_check_ok` e `sound_check_bad` fanno lo stesso per il controllo visivo della scheda con la telecamera della testa (spenti per impostazione predefinita; una voce dice che il controllo è corretto o non è corretto).
* **Più macchine e stazioni**: con `connection = server`, `drillpro --machines` elenca tutte le macchine del server, raggruppate per stazione, con ciò che fa ciascuna, il suo lavoro e i lavori pronti (il server risponde per tutte insieme), e `drillpro --machine ID` invia i lavori di questo programma a quella macchina invece che a quella del file di macchina; le macchine lavorano insieme, un lavoro su ciascuna.
* **Il collegamento con il server è quello della suite:** il programma parla con il server EH3D tramite `eh3d-serverclient` di EH3D-COMMON, il client di tutti i programmi di macchina. Ogni richiesta ha un limite di tempo e nuovi tentativi con pause crescenti, una richiesta che crea un lavoro non viene mai inviata due volte e i rifiuti del server vengono spiegati dal loro codice nella lingua del sistema. Il file di macchina accetta `server_timeout_s` (da 1 a 120, 15 predefinito), `server_retries` (da 0 a 5, 2 predefinito) e `server_mdns` (`off` predefinito) oltre a `server_address`, `server_token`, `server_machine` e `server_max_answer_mib`. `drillpro --server-status` chiede al server come sta e stampa le metriche del collegamento (richieste, tentativi, latenza). Un server scritto `https://` si usa solo con il certificato salvato in `server_tls_pin`.
* **La connessione scelta nella finestra Config:** un menu a tendina con i cinque modi in cui il lavoro raggiunge la macchina (il simulatore, la porta seriale, un adattatore USB, il nodo EH3D e il server EH3D) e, sotto, ciò che serve a ciascuno: una porta, un indirizzo e un token, una macchina del server; ciò che si sceglie viene controllato, applicato con OK e scritto nel file di macchina senza toccarne le altre righe.
* **Un cursore che lampeggia:** il cursore di un campo numerico o di testo in modifica lampeggia (mezzo secondo acceso, mezzo secondo spento), come nelle schermate che segue.
* **Pannelli con ponticelli e lavori che continuano:** un pannello può avere ponticelli all'esterno (quanti, di che larghezza, dove) e un lavoro può escludere i fori già fatti, così continua dopo uno stop; la finestra si apre massimizzata.
* **Un tavolo non piano, avvisi parlati e il nodo della testa di foratura:** le opzioni di un lavoro possono portare la mappa delle altezze del tavolo, e ogni foro viene fatto alla stessa profondità nella scheda sia il tavolo alto o basso (senza mappa non cambia nulla); il suono della fine del lavoro e della richiesta di utensile può essere una voce (`sound_finish = voice:es:f`) dalla cartella `voices` accanto al programma; e il file di macchina può nominare il nodo della testa di foratura (`head_node`, `head_address`, `head_token`, `head_certificate`, `head_camera`) per l'interfaccia moderna.
* **Il token del nodo non viaggia mai:** con `connection = node` il programma risponde alla sfida del nodo con la prova HMAC di `node_token` e sigilla ogni ordine successivo con una chiave di sessione e un contatore, così chi ascolta la rete non può leggere il token né ripetere un ordine. Un nodo il cui firmware non chiede ancora la prova viene rifiutato, a meno che il file della macchina dica `node_plain_token = on` (spento per impostazione predefinita; il token viaggia allora in chiaro).
* **Un riepilogo prima dell'avvio e una prova a secco:** prima che un lavoro muova una macchina reale il piano esatto viene seguito su carta, come lo legge l'unità di controllo, e una finestra mostra cosa fa il lavoro, quanto dura, fin dove arriva ogni asse e cosa sembra sbagliato nel file (un lavoro minuscolo o lontano dall'angolo, più grande del piano o deformato da una scala diversa da 1); il lavoro parte solo se viene accettato. Un piano che porterebbe un asse fuori dalla sua corsa viene rifiutato (`dry_run = reject`, predefinito) o solo segnalato (`warn`). Lo regolano `confirm_start`, `dry_run_margin_mm`, `sanity_tiny_mm` e `sanity_far_mm` del file della macchina. La misura e il riepilogo vengono da `eh3d-summary` in EH3D-COMMON, così ogni programma dice la stessa cosa.
* **Avanzamento a tempo e tempo rimasto:** la finestra di un lavoro mostra quanta parte è fatta in base al tempo che i passi richiedono sulla macchina (i riferimenti, i movimenti lunghi e le attese pesano quanto durano; non tutto conta come un foro) e il tempo rimasto; i fori fatti vengono da segni che il piano stesso porta.

### 🆚 L'originale e questa versione

L'originale è il programma chiuso per MS-DOS di Bungard che comanda le macchine CCD. Questa versione è riscritta a partire da registrazioni di ciò che fa l'originale (le sue schermate, i suoi file e ciò che invia all'unità di controllo); non contiene codice dell'originale. Cosa è uguale e cosa è diverso:

| Aspetto | Originale (MS-DOS) | Questa versione |
|---|---|---|
| Computer | Solo un PC con MS-DOS (o un emulatore) | Windows, Linux e macOS, 32 e 64 bit; una versione da console per SSH e vecchi PC |
| Schermate | Modo testo 80x25 | Le stesse schermate classiche per impostazione predefinita, verificate cella per cella con l'originale, con il mouse e una finestra che scala da 640x400 a 1080p e oltre; `--modern` offre un'interfaccia a menu e EH3D-BUNGARD-GUI una grafica |
| Lingue | Quella del programma | Otto: inglese, spagnolo, italiano, tedesco, francese, portoghese, cinese e giapponese, da cambiare dal menu o con `--lang` |
| Pannelli | Copie della scheda sul tavolo | Copie della scheda sul tavolo; un lavoro interrotto a metà può continuare dal foro successivo |
| Collegamento alla macchina | La porta seriale del computer verso l'unità di controllo | Il simulatore per impostazione predefinita; su una macchina reale la porta seriale, un adattatore USB seriale, l'EH3D-NODE-BUNGARD in rete o l'EH3D-SERVER, scelto da un menu a tendina nella finestra Config |
| Aggiunte | Nessuna di queste | Un simulatore che esegue un lavoro intero, suoni per la fine del lavoro e per la richiesta di utensile, più macchine insieme tramite il server, archivi ZIP di lavoro, contorni DXF e Gerber, un cursore lampeggiante e una suite di test che gira a ogni modifica |
| Sorgente e licenza | Chiuso, proprietario | Open source (GPL-3.0-or-later), scritto in Rust |
| Maturità | Anni di uso su macchine reali | Molto più giovane: su una Bungard CCD MTC sono stati eseguiti la corsa di riferimento, i movimenti di ogni asse e un lavoro di foratura completo; mandrino, aspiratore, cambio utensile e passi per millimetro non sono dichiarati provati |
* **Otto lingue:** le schermate di testo, i menu e i dialoghi parlano inglese, spagnolo, italiano, tedesco, francese, portoghese del Portogallo, cinese e giapponese, e così i guasti formulati dal programma stesso (il dettaglio dato dal sistema o dal collegamento appare così com'è). Un file di impostazioni che indica `pt-br` o `fr-ca` è letto come portoghese o francese; uno che indica una lingua che il programma aveva e non ha più parte in inglese.

## 🧩 Ruolo in EH3D

EH3D-DRILLPRO è un programma autonomo della famiglia EH3D per macchine la cui unità di controllo richiede che sia il PC a generare ogni passo del motore. EH3D-ROUTEPRO, il suo fratello per la fresatura, riutilizza il suo protocollo, lo schermo e il supporto delle lingue. Per i lavori impacchettati in archivi ZIP usa un crate di EH3D-COMMON (`eh3d-archive`), che deve stare accanto per compilare; il lettore Excellon di EH3D-CORE-LIBS potrebbe sostituire il suo in futuro. I file della macchina (quello di foratura, l'HP-GL, le tabelle degli utensili e la configurazione della macchina) vengono dal crate `eh3d-bungard-formats` di EH3D-COMMON, che deve stare anch'esso accanto.

## 🏛️ Architettura

<p align="center">
  <img src="images/architecture.svg" alt="Architettura di EH3D-DRILLPRO: chi lo usa, che cosa contiene e da che cosa dipende" width="100%">
</p>

Come si incastrano le parti di questo repository: chi lo usa, che cosa contiene e da che cosa dipende. L'immagine è disegnata da `docs/architecture.json` e verificata rispetto al codice.

## 🖼️ Schermate

<p align="center">
  <img src="images/screens/drillpro-01-main.png" alt="Schermata principale del programma classico" width="80%">
</p>

<p align="center"><em>La schermata principale del programma classico, come la disegna il programma della macchina: scala, offset e ritaglio, i vettori del lavoro e i pulsanti.</em></p>

<p align="center">
  <img src="images/screens/drillpro-02-tools.png" alt="Finestra dei dati degli utensili" width="80%">
</p>

<p align="center"><em>I dati degli utensili: la corsa extra, l'avanzamento e la velocità del mandrino di ogni posto del cambio, e quanto è stato usato ogni utensile.</em></p>

<p align="center">
  <img src="images/screens/drillpro-03-config.png" alt="Finestra dei parametri della macchina" width="80%">
</p>

<p align="center"><em>I parametri della macchina: le coordinate dei file, l'ordinamento dei fori, le velocità, le rampe, la correzione e la lingua.</em></p>

<p align="center">
  <img src="images/screens/drillpro-04-connection.png" alt="Connessione con la macchina, con l'elenco dei modi per raggiungerla" width="80%">
</p>

<p align="center"><em>La connessione con la macchina: il modo scelto nel menu a tendina e ciò che serve (qui il server EH3D).</em></p>

## 🚀 Avvio rapido

Serve una toolchain Rust stabile.

```bash
cargo build --release --features gui
cargo test --workspace --features gui,console
cargo clippy --workspace --all-targets --features gui,console -- -D warnings
cargo fmt --all --check
python -I tools/ci_validate.py
```

Avvialo con `run.bat` (Windows) o `./run.sh` (Linux e macOS); entrambi compilano prima il programma se serve: `run.bat [FILE.NCD] [--lang en|es|it|de|fr|pt|zh|ja] [--data DIR] [--dump]`. `--data` è la cartella con `DRILLPRO.DTD` e `DRILLPRO.DCF` (predefinita: `testdata/`) e `--dump` stampa lo schermo come testo semplice. Tasti: `Alt` più la lettera evidenziata apre un menu, le frecce spostano, `Invio` accetta, `Esc` torna indietro; la barra dei menu si può anche cliccare. Cinese e giapponese richiedono un font CJK tra quelli di sistema. `--connection FILE` indica un file della macchina diverso da quello predefinito (`%APPDATA%\EH3D\machine.cfg` su Windows, `~/.config/eh3d/machine.cfg` altrove); senza file della macchina il programma gira sul simulatore. `--modern` avvia l'interfaccia a menu al posto delle schermate classiche. Un file di foratura che non dichiara come sono scritti i suoi numeri (un file macchina senza intestazione, `INCH` da solo) è rifiutato finché non si sceglie un formato: `--drill-format mils|inch-2.4-tz|inch-2.4-lz|metric-3.3-tz|metric-3.3-lz`, conservato in `DRILLPRO.FMT` della cartella dei dati (`ask` toglie la scelta). Anche le schermate lo chiedono: quando un file così è rifiutato, una finestra propone i formati e conserva quello scelto (il solo Invio non ne sceglie nessuno), e la finestra dei parametri (`--modern`: `F` nella configurazione) lo cambia in seguito.

## 🧪 Test

La suite ha 637 test (`cargo test --workspace`). Verificano i formati di file (il file di foratura, la tabella degli utensili e il file della macchina, e la loro riscrittura), la pianificazione del lavoro, il protocollo sul simulatore (byte, movimento, la corsa di riferimento, i bit di latch, il collegamento con il nodo e il blocco di sicurezza che si rifiuta di muovere finché non è armato), le schermate classiche cella per cella e le schermate in tutte e otto le lingue. La CI esegue anche `cargo fmt --check` e `cargo clippy` con gli avvisi come errori, e `python -I tools/ci_validate.py` controlla il manifesto, le versioni, il changelog e gli otto README. Una simulazione di guasti (`eh3d_drillpro_protocol::faulty`) avvolge il simulatore e fa fallire il collegamento di proposito - un'unità che non risponde, una linea di guasto bloccata alta, un finecorsa che non si chiude mai, un cavo staccato a metà esecuzione, uno stato illeggibile e byte persi con seme fisso - e i test verificano il messaggio, l'arresto e il ripristino. Non è stata eseguita su una macchina reale.

Autotest per il giorno in cui il programma incontra la macchina: `python tools/machine_selftest.py` legge il file della macchina (`DRILLPRO.DCF`) e la tabella degli utensili e li controlla con il modello (velocità rispetto alla linea seriale, accelerazione, tempo di avvio del mandrino, velocità degli utensili, profondità); `--measure` guida una misura con il cronometro e scrive una proposta di file macchina come file nuovo, mai sopra il tuo. Non invia nulla alla macchina. I suoi test girano nella CI (`python -I -m unittest discover -s tools -p "test_*.py"`). I passi manuali sono in [docs/HARDWARE_CHECKLIST.md](docs/HARDWARE_CHECKLIST.md).

## 🏗️ Compilazione e rilascio

La versione sta in `Cargo.toml` e in `eh3d.project.json`, e ogni versione ha la sua voce in [CHANGELOG.md](CHANGELOG.md). Le release sono pubblicate su GitHub.

**Pacchetti già pronti:** ogni versione pubblicata contiene un pacchetto per Windows (zip), Linux (tar.gz) e macOS (Apple silicon e Intel, tar.gz) con il programma, la licenza e questo README, ciascuno con il suo SHA-256 accanto. Sono costruiti dal workflow `Release binaries` di questo repository. Scaricane uno dalla pagina Releases; su Linux la finestra richiede X11 o Wayland.

## 📂 Struttura del repository

<p align="center">
  <img src="images/repository-structure.svg" alt="Struttura del repository EH3D-DRILLPRO" width="100%">
</p>

<details>
<summary>Versione testuale dell'albero</summary>

```text
EH3D-DRILLPRO/
├── src/
│   ├── classic/                                 le schermate, i dialoghi e i tasti classici del programma MS-DOS
│   ├── job.rs runner.rs                         ordinare i fori ed eseguire il lavoro nel suo thread
│   ├── app.rs screen.rs textapp.rs              lo schermo di testo 80x25 e i menu moderni
│   ├── eh3dfile.rs                              progetto .eh3d: entra il lavoro, escono i piani
│   ├── i18n.rs texts.rs                         le otto lingue e i loro testi
│   ├── gui.rs console.rs bin/                   la finestra, la versione da terminale e gli eseguibili
│   ├── server_link.rs cli.rs                    il collegamento con EH3D-SERVER e la riga di comando
│   ├── lib.rs                                   la radice della libreria
│   ├── crash.rs runlog.rs                       il registro degli arresti e dei lavori
│   ├── drill_format.rs                          il formato di un file di foratura senza formato
│   ├── input_guard.rs                           i limiti dei file letti
│   ├── dryrun.rs summary.rs                     la prova a vuoto e il riepilogo
│   ├── hold.rs progress.rs                      la pausa di un lavoro e il suo avanzamento
│   └── server_wire.rs work_contract.rs          le richieste al server e il loro contratto
├── protocol/src/
│   ├── safety.rs                                il blocco che impedisce di muovere finché non è armato
│   ├── motion.rs positioner.rs                  movimento in millimetri con rampe
│   ├── execute.rs job.rs                        trasformare un lavoro nel flusso di byte
│   ├── homing.rs latches.rs faulty.rs           la corsa di riferimento, i bit di latch e il collegamento che si guasta apposta
│   ├── serial.rs node.rs nullmodem.rs           porta seriale, nodo e simulatore
│   ├── connection.rs tuning.rs                  il file della macchina e i suoi valori di taratura
│   ├── lib.rs                                   la radice della crate del protocollo
│   ├── link_auth.rs                             la risposta alla sfida del nodo
│   └── sound.rs                                 i suoni di un lavoro: fine e utensile
├── tests/                                       formati, pianificazione, schermate classiche e schermate in tutte le lingue
├── docs/                                        le note sul protocollo, le schermate classiche, la guida alla connessione e il file della macchina con tutti i valori
├── testdata/                                    piccoli file di esempio scritti per i test
├── config/                                      la configurazione base, spiegata riga per riga
├── examples/                                    esempi, da un foro a 20000
├── tools/                                       controllo di CI, del README e strumenti per le immagini
├── images/                                      banner, le due immagini e le schermate
├── .github/                                     workflow di CI e di rilascio, modelli di issue e pull request
├── build.sh build.bat                           script di compilazione e test
├── run.sh run.bat                               avviano il programma
├── eh3d.project.json                            manifesto: versione, ruolo, maturità e comando di compilazione
├── Cargo.toml Cargo.lock                        il pacchetto Rust e le sue dipendenze bloccate
├── rust-toolchain.toml                          la toolchain Rust fissata
├── CHANGELOG.md                                 cosa è cambiato in ogni versione
├── AGENTS.md                                    le regole per chi modifica il repository
├── SECURITY.md SUPPORT.md                       come segnalare una vulnerabilità e dove chiedere
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   come contribuire, codice di condotta e licenza
```

</details>

## 🗺️ Roadmap e limiti noti

**Limiti noti oggi**

* Su una Bungard CCD MTC sono stati eseguiti la corsa di riferimento dei tre assi, i movimenti di ogni asse e un lavoro di foratura completo. Il mandrino, l'aspirapolvere, il cambio utensile, i passi per millimetro (verificati solo rispetto alla configurazione dell'originale) e qualsiasi altra cosa non sono dichiarati provati.
* `docs/PROTOCOL.md` elenca ancora parti del protocollo che sono ipotesi; il livello di protocollo si rifiuta di muovere qualsiasi cosa finché non è stato armato.
* I lettori di file sono stati provati solo con piccoli file di esempio scritti per i test, non con file di schede reali.
* La connessione al server (`connection = server`) è stata provata solo contro il simulatore.
* Il cambio utensile dei modelli ATC non ha girato su una macchina reale; i modelli XL non sono coperti. Cinese e giapponese richiedono un font CJK tra quelli di sistema.

**Prossimi passi**

* Verificare sulla macchina i passi per millimetro, il mandrino, le uscite dell'aspiratore e il cambio utensile.
* Provare i lettori di file con file di schede reali.
* Provare il cambio utensile dei modelli ATC su una macchina reale.
* Sostituire il proprio lettore Excellon con quello di [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS) quando sarà pronto.

## 🌍 Lingue

Il README e i testi esistono in inglese, spagnolo, francese, italiano, tedesco, cinese, giapponese e portoghese europeo.

## 🔗 Progetti correlati

* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): il fratello per la fresatura; usa il protocollo, lo schermo e le lingue di questo progetto
* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): i lettori Excellon e G-code condivisi della suite
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): il contenitore di progetto e i tipi di telemetria macchina della suite
* [EH3D-NODE-BUNGARD](https://github.com/JuanenRac/EH3D-NODE-BUNGARD): un nodo ESP32-S3 (Ethernet o Wi-Fi) che sta nel quadro della macchina, invia i passi dalla propria porta seriale con la temporizzazione che un adattatore USB non riesce a mantenere, legge le spie della macchina e comanda il variatore del mandrino; ha un proprio pannello web
* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER): il centro della famiglia EH3D: riceve i lavori di questo programma (`connection = server`) e degli altri client, e li esegue sulla macchina tramite il suo nodo

## 📚 Documentazione

* [Note sul protocollo](docs/PROTOCOL.md): ciò che si sa su come viene pilotata l'unità di controllo e ciò che resta un'ipotesi.
* [Connessione e messa a punto](docs/CONNECTION.md): il file della macchina, le tre connessioni e ogni valore ([esempio](docs/machine.cfg.example))
* [Le schermate classiche](docs/CLASSIC.md): come si riproducono e si verificano le schermate del programma MS-DOS
* [Registro delle modifiche](CHANGELOG.md)
* [Ambito](docs/SCOPE.md): a cosa serve il programma, cosa non farà e cosa non decide mai.
* [Requisiti](docs/REQUIREMENTS.md): il registro delle capacità, lo stato di ciascuna e il test che la mostra.
* [Stato](docs/STATUS.md): cosa esiste, cosa manca e cosa è ancora aperto.
* [Non ancora](docs/NOT_YET.md): buone idee lasciate fuori da questa versione.
* [Avvisi di terze parti](docs/THIRD_PARTY_NOTICES): i crate con cui è costruito il programma, le loro licenze e le note di copyright.
* [Regole per modificare il repository](AGENTS.md): le regole per chi modifica il repository.

## 🤝 Contribuire e comunità

* Prima di una pull request esegui `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --features gui,console -- -D warnings`, `cargo test --workspace` e `python -I tools/ci_validate.py`: tutto deve passare. Vedi [CONTRIBUTING.md](CONTRIBUTING.md) e il [codice di condotta](CODE_OF_CONDUCT.md).
* Il README esiste in otto lingue: una modifica al testo si fa in tutti e otto i file, e le due immagini sono disegnate da `docs/architecture.json` e `docs/structure.json` con `tools/make_architecture.py` e `tools/make_structure.py`.
* Non descrivere come funzionante su una macchina ciò che è stato provato solo sul simulatore.
* Segnala una vulnerabilità in privato: [SECURITY.md](SECURITY.md). Domande, idee e segnalazioni: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTORE

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENZA

Software: GPL-3.0-or-later. Vedi [LICENSE](LICENSE). I progetti hardware della suite usano la CERN OHL-S.
