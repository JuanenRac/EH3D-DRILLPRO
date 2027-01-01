<!-- =============================================================================
EH3D-DRILLPRO
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-DRILLPRO banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-DRILLPRO
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | 🇩🇪 <b>Deutsch</b> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Eine plattformübergreifende Neuimplementierung des Bohr-Ablaufs der klassischen DOS-Software für Bungard-CCD-Maschinen in Rust, mit einer an das Original angelehnten Textmodus-Oberfläche in acht Sprachen

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.3.8-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Ehrlichkeitscheck - was heute tatsächlich läuft:** ein Rust-Programm mit einer 80x25-Textoberfläche, das Excellon-Bohrdateien `.NCD`, die Werkzeugtabelle und die Maschinenkonfiguration liest, die Bohrungen ordnet, anzeigt und den ganzen Auftrag entweder **gegen einen Simulator** (Standard) oder, wenn die Maschinendatei es vorgibt, **an einer echten Maschine** über die serielle Schnittstelle des Rechners, einen USB-Seriell-Adapter oder den EH3D-NODE-BUNGARD ausführt. 641 Tests laufen auf einem Rechner. An einer echten Bungard CCD MTC wurden die Referenzfahrt der drei Achsen (Z, X und Y bis zu ihren Endschaltern, mit dem Signal „alle drei in Referenz“ der Steuereinheit live bestätigt) und die Bewegungen jeder Achse erprobt; **ein vollständiger Bohrauftrag wurde ebenfalls an ihr ausgeführt**. Spindel, Sauger, Werkzeugwechsel und Schritte pro Millimeter (nur gegen die Konfiguration des Originals geprüft) gelten nicht als erprobt, und auch nichts anderes. Standardmäßig erscheinen die klassischen Bildschirme des MS-DOS-Programms, Zelle für Zelle mit dem Original verglichen; `--modern` startet stattdessen die menügesteuerte Oberfläche. Sie lassen sich mit Tastatur und Maus bedienen, das Fenster kann maximiert werden (der Bildschirm skaliert von 640x400 bis 1080p und mehr), die Konfigurations- und Werkzeugdateien werden in den Dialogen bearbeitet und gespeichert, und die Schaltfläche Info nennt die Bungard-Maschinen CCD und CCD/2 (MTC und ATC unterstützt). Eine Konsolenversion (`drillpro-console`) zeigt dieselben Bildschirme im Terminal, mit Tastatur und Maus und ohne Fenstersystem (SSH, Textkonsole, alter PC). Die Pakete jeder Version enthalten die Basiskonfiguration, Zeile für Zeile erklärt, und einen Ordner `examples` von einem Loch bis zu zwanzigtausend. Der Werkzeugwechsler der ATC-Modelle (automatischer Werkzeugwechsel) arbeitet nach einer Aufzeichnung des Originals und lief noch nicht an einer echten Maschine.

---

> **Stand von Sicherheit und IT-Sicherheit:** dieses Programm ist kein Sicherheitssystem. Bei einer echten Verbindung (`connection` in der Maschinendatei) **bewegt Start die Maschine**: Werkzeug herausnehmen, eine Hand am Netzschalter der Maschine halten und `Esc` bereithalten, das den Auftrag stoppt und die Schrittmotortreiber abschaltet (in den klassischen Ansichten pausiert beim Bohren das erste `Esc` am Ende des Lochs, das zweite stoppt). Die Endschalter überwacht die Steuereinheit der Maschine selbst (sie stoppt eine Achse am Schalter von allein); diese Software hat keinen eigenen Not-Aus, und falsche Schrittbytes oder Geschwindigkeiten können das Werkzeug in das Werkstück oder den Tisch fahren oder die Motoren Schritte verlieren lassen. Die Protokollschicht weigert sich, etwas zu bewegen, bevor sie scharf geschaltet wurde, und das Programm schaltet sie scharf, sobald es sich verbindet: Eine echte Verbindung in der Maschinendatei ist die Erklärung des Bedieners, dass die Maschine bereit ist. Das Protokoll stützt sich auf die Aufzeichnung des Originalprogramms in einem Emulator (die Golden-Tests); an einer echten Maschine gelten nur die Referenzfahrt, die Bewegungen jeder Achse und ein vollständiger Bohrauftrag als erprobt. Das Projekt ist unabhängig: Es wird nicht von Bungard Elektronik hergestellt, empfohlen oder unterstützt, und Produktnamen erscheinen nur, um zu sagen, mit welchen Dateiformaten und Maschinen es arbeiten soll.

## 📋 Auf einen Blick

| | |
|---|---|
| Version | `0.3.8` |
| Reifegrad | Gerüst |
| Tests | 641 |
| Technologie-Stack | Rust |
| Auf echter Hardware | Ja, an einer Bungard CCD MTC: die Referenzfahrt, die Bewegungen jeder Achse und ein ganzer Auftrag. Spindel, Sauger, Werkzeugwechsel und Schritte pro Millimeter gelten nicht als erprobt. Ohne Maschinendatei läuft es im Simulator |

**Springe zu:** [Überblick](#-überblick) · [Architektur](#-architektur) · [Schnellstart](#-schnellstart) · [Tests](#-tests) · [Struktur](#-struktur-des-repositorys) · [Verwandte](#-verwandte-projekte)

## 🚦 Projektstatus

Jede Zeile ist ein Teil dieses Repositorys, und die Ampel sagt, wie weit er heute ist. Sie beruht auf dem, was das Repository zeigen kann (Tests, Builds, Läufe), nicht auf dem, was geplant ist.

🟢 Fertig und überprüft · 🟡 Funktioniert, mit bekannten Grenzen · 🟠 Teilweise fertig oder noch nicht überprüft · 🔴 Nicht gemacht oder funktioniert nicht

| Bereich | Stand | Was das hier bedeutet |
|---|---|---|
| Software | 🟡 | Ein Rust-Programm mit 80x25-Textbildschirm liest die Bohrdatei, die Werkzeugtabelle und die Maschinendatei, ordnet die Bohrungen und führt den ganzen Auftrag gegen einen Simulator aus, oder auf einer echten Maschine, wenn die Maschinendatei es sagt. |
| Tests | 🟡 | 641 Tests bestehen (`cargo test --workspace`): die Formate, die Auftragsplanung, das Protokoll am Simulator und die Bildschirme in allen acht Sprachen. |
| Dateileser | 🟡 | Die Bohrdatei `.NCD`, die Werkzeugtabelle `DRILLPRO.DTD` und die Maschinendatei `DRILLPRO.DCF` werden gelesen; nur mit kleinen, für die Tests geschriebenen Beispieldateien, nicht mit Dateien echter Platinen. |
| Maschinenprotokoll | 🟠 | Das Byte-Protokoll der Steuereinheit wurde per Reverse Engineering nachgebaut, und `docs/PROTOCOL.md` nennt noch Teile, die Hypothesen sind; die Protokollschicht bewegt nichts, bevor sie scharfgeschaltet wurde. |
| Oberfläche | 🟡 | Der Textbildschirm, die Menüs, der Dateidialog und die Vektoransicht der Bohrungen sprechen alle acht Sprachen (getestet); Chinesisch und Japanisch brauchen eine CJK-Schrift im System. |
| Echte Hardware | 🟠 | An einer Bungard CCD MTC wurden der Referenzlauf der drei Achsen, die Bewegungen jeder Achse und ein ganzer Bohrauftrag ausgeführt. Spindel, Sauger, Werkzeugwechsel, Schritte pro Millimeter (nur mit der Konfiguration des Originals abgeglichen) und alles andere gelten nicht als erprobt. |
| Betriebssicherheit | 🟡 | `Esc` (in den klassischen Ansichten beim Bohren zweimal) stoppt ein Eintauchen oder den Spindelstart in Sekundenbruchteilen und eine lange X/Y-Fahrt in etwa einer Sekunde, schaltet die Schrittmotortreiber ab, und die Steuereinheit der Maschine überwacht die Endschalter; die Software hat keinen eigenen Not-Halt. |
| Serververbindung | 🟠 | Mit `connection = server` schickt das Programm den Auftrag an EH3D-SERVER und verfolgt dessen Fortschritt; dieser Weg wurde nur gegen den Simulator geübt. |
| Fertige Pakete | 🟡 | Die erste Veröffentlichung enthält Pakete für Windows, Linux und macOS (Apple Silicon und Intel), jeweils mit SHA-256, gebaut vom Release-Workflow. |
| Dokumentation | 🟡 | README in acht Sprachen, die Protokollnotizen mit dem, was noch Hypothese ist, und die Anleitung zur Maschinendatei mit jedem Abstimmwert. |

## 🎯 Überblick

* Die **Dateileser**: Excellon-Bohrdateien `.NCD` (mit oder ohne `M48`-Kopf, modale Koordinaten, imperiale Einheiten von 1 mil), die Werkzeugtabelle `DRILLPRO.DTD` und die Maschinenkonfiguration `DRILLPRO.DCF`.
* Der **Auftragsplaner**: ordnet die Bohrungen (wie in der Datei, zuerst X, zuerst Y oder kürzester Weg) und hält sie nach Werkzeug gruppiert.
* Die **Oberfläche**: ein 80x25-Textbildschirm mit CGA-Farben, Menüs, einem Dateidialog und einer Vektoransicht der Bohrungen in einem Fenster. Sie spricht Englisch, Spanisch, Italienisch, Deutsch, Französisch, Portugiesisch, Chinesisch und Japanisch: Die Sprache wählen Sie im Menü oder mit `--lang` beim Start.
* Das **Maschinenprotokoll** (`protocol/`, Crate `eh3d-drillpro-protocol`): eine Bibliothek ohne Oberfläche: Byte-Transport (serielle Schnittstelle oder Simulator), Bewegungsplanung in Millimetern mit Beschleunigungsrampen und eine Sicherheitssperre, die Bewegung verweigert, bis sie scharf geschaltet ist.
* Der **Simulator**: Der ganze Auftrag läuft ohne Hardware bis zum Ende; die Tests verwenden ihn.
* Die **Maschinen**: die mit einer Steuereinheit an der seriellen Schnittstelle, die die DOS-Software 4.6 nutzte: Bungard CCD MTC und CCD/2 MTC (manueller Werkzeugwechsel; die CCD/2 hat den kleineren Tisch von 325 x 270 mm). Tischgröße und die übrigen Maschinenkonstanten stammen aus der Konfigurationsdatei der Maschine. Erprobt wurde nur eine CCD MTC, und die Ausgänge für Bohrspindel und Staubsaugerschaltung sind noch nicht erprobt. Auch die beiden ATC-Modelle (CCD ATC und CCD/2 ATC, automatischer Werkzeugwechsel) sind abgedeckt, über die Leiste des Werkzeugwechslers in der Maschinendatei; die Werkzeugwechsel folgen einer Aufzeichnung des Originals und liefen noch nicht an einer echten Maschine. Die XL-Modelle und die späteren Maschinen haben eine eigene moderne Steuereinheit und Software und sind nicht abgedeckt.
* Die **Maschinendatei** (`machine.cfg`, von DRILLPRO und ROUTEPRO gemeinsam genutzt): wie der Auftrag zur Maschine gelangt (`demo` Simulator, `rs232` die serielle Schnittstelle des Rechners selbst, `usb` ein USB-Seriell-Adapter oder `node` der EH3D-NODE-BUNGARD über das Netzwerk) und, ein Wert pro Zeile, alles, was an einer echten Maschine abgestimmt wurde: Suchgeschwindigkeiten und Rampen, der Kalibriersprung, die Grenzen der Motoren. Zwei seiner Werte: `server_max_answer_mib` (Standard 8, 1 bis 256) ist das Meiste, was das Programm aus einer Antwort des Servers liest, und `level_max_lift_mm` (Standard 2, 0,1 bis 20) ist das Meiste, um das die Korrektur einer Höhenkarte Z an einem Punkt einer Route anheben oder absenken darf; eine Karte, die mehr verlangt, wird abgelehnt. Aufträge, die direkt von diesem Rechner an einer Maschine laufen, werden beim Start und am Ende in `eh3d-jobs.log` im Datenordner vermerkt (`job_log`, standardmäßig an).
* Ein Auftrag lässt sich pausieren: Er hält nach dem laufenden Loch oder Pfad mit dem Kopf frei über der Platine (`P` in den Menüansichten, `Esc` in den klassischen, dort setzt `Cont.` fort); mit `pause_spindle = stop` hält auch die Spindel an, und vor der nächsten Bewegung wird nochmals gefragt. Ein Auftrag auf EH3D-SERVER kann von hier nicht pausiert werden; Abbrechen geht jederzeit wie bisher.
* Die **Referenzfahrt**: Z fährt bis zu seinem Endschalter, dann X und Y, danach ein sanfter Kalibriersprung. Die Steuereinheit meldet „alle drei Achsen in Referenz“ auf der RI-Leitung, die das Programm überwacht; steht die Maschine geparkt, überspringt es die Suchläufe, fährt X und Y 10 mm von ihren Schaltern weg und sucht sie erneut, sodass es ihr Ankommen live sieht.
* **Ruhige Bewegung**: Bewegungen gehen als ein durchgehender Strom hinaus, dessen Bytepositionen die Zeit tragen (ein USB-Adapter liefert die Bytes sonst in Schüben), Z fährt Byte für Byte, und ein Stopp bricht den Auftrag ab und schaltet die Schrittmotortreiber ab: Eine Z-Bewegung oder ein Spindelstart wird in Sekundenbruchteilen mittendrin abgebrochen, eine als durchgehender Strom gesendete X/Y-Bewegung beendet erst das schon gesendete Stück (etwa eine Sekunde).
* **Ein Plan auf dem Papier, ohne Maschine** (`drillpro-plan DATEI.NCD [--data VERZ] [--lang CODE]`): berechnet, was ein Auftrag mit denselben Bohrungen, Werkzeugen, Magazin und Maschinendatei tun würde, die ein Start verwendet, und gibt die Bohrungen, die Werkzeuge, die Schritte des Plans, die ausgelassenen Bohrungen, wie weit jede Achse fährt, die Zeit, die Prüfungen der Arbeit und das Urteil gegenüber dem Verfahrweg aus. Es wird nichts verbunden oder gesendet. Die Pläne der Beispieldateien sind in `tests/golden/` gespeichert und werden von einem Test verglichen, sodass eine Änderung, die einen Schritt, eine Zeit oder eine Prüfung verschiebt, auffällt.
* **Die Optionen des Formulars im Plan auf dem Papier und doppelt gebohrte Löcher:** `drillpro-plan` versteht außerdem `--sort none|x|y|special`, `--from N` und `--to N` (die Vektoren der Datei, ab 1 gezählt), `--skip-tool T` (beliebig oft), `--skip-duplicates`, `--per-tool` (eine Zeile je Werkzeug mit seinen Bohrungen und dem Verfahrweg des Bohrers) und `--check` (der Exit-Code ist 1, wenn der Plan den Verfahrbereich der Maschine verlässt). Eine Datei, die ein Loch doppelt bohrt (dasselbe Werkzeug am selben Ort), sagt beim Laden, wie viele es sind; `--skip-duplicates` (die Auftragsoption `skip_duplicates`, standardmäßig aus) lässt die Wiederholungen aus und der Plan zählt sie (`repeats left out`).
* **Das Projekt der Suite (`.eh3d`)** (`src/eh3dfile.rs`): `drillpro-plan project info FILE.eh3d` zeigt die Ebenen des Auftrags (der Zweig `manufacturing/`, ein `.eh3dproj`-Paket) und die im Projekt abgelegten Pläne und endet mit dem Code 1, wenn sie veraltet sind; `drillpro-plan project plan FILE.eh3d [--layer NAME]` plant jede Bohr-Ebene des Auftrags (oder die genannte) und legt jeden Plan nur im Zweig `drillpro/` ab, mit einer Kopie der Ebene und dem Inhalt des Zweigs, aus dem sie stammt. Das Fenster und die Terminalversion öffnen eine `.eh3d`-Datei und fragen, wenn ihr Auftrag mehr als eine Bohr-Ebene hat, welche geöffnet werden soll, statt die erste zu nehmen (`--layer NAME` beantwortet das auf der Befehlszeile, auch für ein ZIP-Archiv mit mehreren Bohrdateien); der Bildschirm nennt, welche Ebene von wie vielen offen ist und welche nicht mit ihr gebohrt werden, auch am Ende eines Auftrags an einer echten Maschine, sagt, wann die Pläne veraltet sind, und `Strg+S` legt den Plan dieser Ebene ab. Es entsteht keine Datei für die Maschine. Mit erfundenen Dateien ohne Bildschirm getestet; noch von keiner Person ausprobiert. Würde das Speichern eines Plans eine Signatur des Projekts oder seines Zweigs entfernen, fragen die Bildschirme vorher, mit `Nein` als Antwort der Eingabetaste, und schreiben ohne Zustimmung nichts. Ein Projekt, das ein anderes Programm gespeichert hat, seit es geöffnet oder beschrieben wurde, wird nicht überschrieben, auch nicht, wenn es während einer offenen Frage gespeichert wurde: Die Bildschirme sagen es in den acht Sprachen und bieten an, es neu zu lesen, den Plan in einer Kopie unter anderem Namen zu speichern oder zu schließen; `drillpro-plan project plan` lehnt es ebenfalls ab.
* **Exit-Codes** (`src/bin/drillpro_plan.rs`): `drillpro-plan` endet mit `0`, wenn der Lauf gut verlief, mit `1`, wenn eine Prüfung nicht bestanden wurde (`--check` mit einem Plan außerhalb des Verfahrbereichs, veraltete Pläne eines Projekts) oder die Arbeit nicht ausgeführt werden konnte (eine Datei fehlt oder lässt sich nicht lesen), und mit `2`, wenn die Befehlszeile falsch benutzt wurde (eine Option oder ein Befehl, den es nicht gibt, ein fehlender oder ungültiger Wert); welche Prüfung fehlschlug, steht in der Meldung, nicht im Code. `--machines` und `--server-status` folgen denselben Codes: `1`, wenn die Maschinendatei nicht gelesen werden kann oder der Server nicht antwortet, `2`, wenn die Maschinendatei keinen Server zum Fragen hat.
* Die **Spindel**: standardmäßig die der Steuereinheit selbst (ihre Latch-Bits, bis 60000 U/min); mit `spindle = node` in der Maschinendatei fragt der Auftrag stattdessen beim EH3D-NODE-BUNGARD an (ein Frequenzumrichter an den Ausgängen des Knotens, jede Drehzahl bis zum Maximum des Knotens, bei jedem Stopp angehalten). Mit einem Knoten lesen die Programme außerdem die Lampen der Maschine, sodass jede Achse, die in Referenz kommt, live gesehen wird, ohne die Home-Leitung mitten im Datenstrom zu lesen.
* Die **Serververbindung** (`connection = server` in der Maschinendatei, mit `server_address`, `server_token` und `server_machine`): Statt die Maschine selbst zu steuern, schickt das Programm den Auftrag an den [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER), der ihn mit den Konstanten der Maschine plant, über den Knoten der Maschine ausführt und dem Programm meldet, wie es läuft; das Programm zeigt den Fortschritt und beantwortet die Dialoge wie gewohnt, `Esc` stoppt den Auftrag auf dem Server, und das Schließen des Programms stoppt ihn nicht.
* **Was der Server dem Laufbildschirm hinzufügt:** Ein Auftrag auf dem Server zeigt unter dem Fortschritt die Überschreitungen der Spindel, die der Server gekappt hat (wenn der Spindelschalter der Maschine auf `warn` steht; bei `reject` lehnt der Server den Auftrag ab und sagt warum) und, wenn die Maschine den Knoten eines Bohrkopfs hat, die Drehzahl der Spindel und ihre Temperatur.
* Die **Auftragsarchive, das Offset-Fenster und die Simulation**: ein Auftrag kann in einem ZIP-Archiv liegen (das Fenster Select File geht hinein, und `drillpro JOB.ZIP` lädt dessen erste Bohrdatei); der Pfeil neben dem Dateinamen listet die Muster `*.NCD`, `*.ZIP` und `*.*`; die Load-Tasten der Werkzeug- und Konfigurationsfenster wählen die zu ladende Datei; an einer echten Maschine fährt das Offset-Fenster sie in die Referenz, folgt jeder Bewegung des Fensters und fährt sie wieder in die Referenz; und der simulierte Auftrag dauert so lange wie auf der Maschine.
* Die **Töne**: `sound_finish` und `sound_tool_change` in der Maschinendatei sind je off (der Standard), `default` (ein Ton des Programms) oder der Pfad einer eigenen WAV-Datei; der erste spielt, wenn ein Auftrag von selbst endet, der zweite, wenn die Maschine ein Werkzeug verlangt. `sound_check_ok` und `sound_check_bad` tun dasselbe für die Sichtprüfung der Platine mit der Kamera des Kopfes (standardmäßig aus; eine Stimme sagt, dass die Prüfung in Ordnung oder nicht in Ordnung ist).
* **Mehrere Maschinen und Stationen**: mit `connection = server` listet `drillpro --machines` alle Maschinen des Servers, nach Stationen gruppiert, mit dem, was jede tut, ihrem Auftrag und den bereiten Aufträgen (der Server antwortet für alle auf einmal), und `drillpro --machine ID` schickt die Aufträge dieses Programms an diese Maschine statt an die der Maschinendatei; die Maschinen laufen gleichzeitig, ein Auftrag auf jeder.
* **Die Verbindung zum Server ist die der Suite:** Das Programm spricht mit dem EH3D-Server über `eh3d-serverclient` aus EH3D-COMMON, den Client aller Maschinenprogramme. Jede Anfrage hat ein Zeitlimit und Wiederholungen mit wachsenden Pausen, eine Anfrage, die einen Auftrag anlegt, wird nie zweimal gesendet, und die Ablehnungen des Servers werden anhand ihres Codes in der Sprache des Systems erklärt. Die Maschinendatei kennt neben `server_address`, `server_token`, `server_machine` und `server_max_answer_mib` auch `server_timeout_s` (1 bis 120, Standard 15), `server_retries` (0 bis 5, Standard 2) und `server_mdns` (Standard `off`). `drillpro --server-status` fragt den Server nach seinem Zustand und gibt die Kennzahlen der Verbindung aus (Anfragen, Wiederholungen, Latenz). Ein mit `https://` geschriebener Server wird nur mit dem in `server_tls_pin` gespeicherten Zertifikat benutzt.
* **Die im Fenster Konfig. gewählte Verbindung:** eine Auswahlliste mit den fünf Wegen, auf denen der Auftrag die Maschine erreicht (der Simulator, die serielle Schnittstelle, ein USB-Adapter, der EH3D-Knoten und der EH3D-Server), und darunter, was jeder braucht: einen Port, eine Adresse und ein Token, eine Maschine des Servers; das Gewählte wird geprüft, mit OK übernommen und in die Maschinendatei geschrieben, ohne deren übrige Zeilen anzutasten.
* **Ein blinkender Cursor:** der Cursor eines numerischen oder Textfelds, das bearbeitet wird, blinkt (eine halbe Sekunde an, eine halbe Sekunde aus), wie auf den Bildschirmen, denen es folgt.
* **Panels mit Haltestegen und fortsetzbare Aufträge:** ein Panel kann Haltestege außen tragen (wie viele, wie breit, wo), und ein Auftrag kann bereits gebohrte Löcher auslassen, so dass er nach einem Halt weitergeht; das Fenster öffnet sich maximiert.
* **Ein Tisch, der nicht eben ist, gesprochene Hinweise und der Knoten am Bohrkopf:** die Optionen eines Auftrags können die Höhenkarte des Tisches tragen, und jedes Loch wird gleich tief in die Platine gebohrt, ob der Tisch hoch oder tief liegt (ohne Karte ändert sich nichts); der Ton für Auftragsende und Werkzeuganforderung kann eine Stimme sein (`sound_finish = voice:es:f`) aus dem Ordner `voices` neben dem Programm; und die Maschinendatei kann den Knoten am Bohrkopf nennen (`head_node`, `head_address`, `head_token`, `head_certificate`, `head_camera`) für die moderne Oberfläche.
* **Das Token des Knotens wird nie übertragen:** Mit `connection = node` beantwortet das Programm die Challenge des Knotens mit dem HMAC-Nachweis von `node_token` und versiegelt jeden weiteren Befehl mit einem Sitzungsschlüssel und einem Zähler, sodass niemand, der das Netz mithört, das Token lesen oder einen Befehl erneut senden kann. Ein Knoten, dessen Firmware den Nachweis noch nicht verlangt, wird abgewiesen, außer die Maschinendatei sagt `node_plain_token = on` (standardmäßig aus; dann geht das Token im Klartext).
* **Eine Zusammenfassung vor dem Start und ein Trockenlauf:** bevor ein Auftrag eine echte Maschine bewegt, wird der genaue Plan auf dem Papier verfolgt, so wie die Steuereinheit die Schritte liest, und ein Fenster zeigt, was der Auftrag tut, wie lange er dauert, wie weit jede Achse fährt und was in der Datei falsch aussieht (eine winzige oder weit von der Ecke entfernte Arbeit, größer als der Tisch oder durch einen Maßstab ungleich 1 gestreckt); der Auftrag startet nur nach Bestätigung. Ein Plan, der eine Achse über ihren Verfahrweg hinausführen würde, wird abgelehnt (`dry_run = reject`, Standard) oder nur gemeldet (`warn`). Eingestellt wird das mit `confirm_start`, `dry_run_margin_mm`, `sanity_tiny_mm` und `sanity_far_mm` der Maschinendatei. Die Messung und die Zusammenfassung stammen aus `eh3d-summary` in EH3D-COMMON, sodass jedes Programm dasselbe sagt.
* **Fortschritt nach Zeit und verbleibende Zeit:** Das Fenster eines Auftrags zeigt, wie viel erledigt ist, gemessen an der Zeit, die die Schritte an der Maschine brauchen (Referenzfahrten, lange Fahrten und Wartezeiten zählen so viel, wie sie dauern; nicht alles zählt wie eine Bohrung), und die verbleibende Zeit; die fertigen Bohrungen kommen aus Markierungen, die der Plan selbst trägt.

### 🆚 Das Original und diese Version

Das Original ist das geschlossene MS-DOS-Programm von Bungard, das die CCD-Maschinen steuert. Diese Version ist neu geschrieben, nach Aufzeichnungen dessen, was das Original tut (seine Bildschirme, seine Dateien und was es an die Steuereinheit sendet); Code des Originals ist nicht enthalten. Was gleich ist und was anders:

| Aspekt | Original (MS-DOS) | Diese Version |
|---|---|---|
| Rechner | Nur ein MS-DOS-PC (oder ein Emulator) | Windows, Linux und macOS, 32 und 64 Bit; eine Konsolenversion für SSH und alte PCs |
| Bildschirme | Textmodus 80x25 | Standardmäßig dieselben klassischen Bildschirme, Zelle für Zelle mit dem Original verglichen, mit Maus und einem Fenster, das von 640x400 bis 1080p und mehr skaliert; `--modern` bietet eine menügeführte Oberfläche, EH3D-BUNGARD-GUI eine grafische |
| Sprachen | Die des Programms | Acht: Englisch, Spanisch, Italienisch, Deutsch, Französisch, Portugiesisch, Chinesisch und Japanisch, im Menü oder mit `--lang` umschaltbar |
| Panels | Kopien der Platine auf dem Tisch | Kopien der Platine auf dem Tisch; ein mittendrin unterbrochener Auftrag kann beim nächsten Loch weitergehen |
| Verbindung zur Maschine | Die serielle Schnittstelle des Rechners zur Steuereinheit | Standardmäßig der Simulator; an einer echten Maschine die serielle Schnittstelle, ein USB-Seriell-Adapter, der EH3D-NODE-BUNGARD im Netz oder der EH3D-SERVER, in einer Auswahlliste im Fenster Config gewählt |
| Zusätze | Keine davon | Ein Simulator, der einen ganzen Auftrag ausführt, Töne für das Auftragsende und die Werkzeuganforderung, mehrere Maschinen gleichzeitig über den Server, ZIP-Auftragsarchive, DXF- und Gerber-Konturen, ein blinkender Cursor und eine Testsuite, die bei jeder Änderung läuft |
| Quelltext und Lizenz | Geschlossen, proprietär | Open Source (GPL-3.0-or-later), in Rust geschrieben |
| Reife | Jahre im Einsatz an echten Maschinen | Viel jünger: Referenzfahrt, Bewegungen jeder Achse und ein ganzer Bohrauftrag wurden an einer Bungard CCD MTC ausgeführt; Spindel, Sauger, Werkzeugwechsel und Schritte pro Millimeter gelten nicht als erprobt |
* **Acht Sprachen:** Textbildschirme, Menüs und Dialoge sprechen Englisch, Spanisch, Italienisch, Deutsch, Französisch, europäisches Portugiesisch, Chinesisch und Japanisch, ebenso die Fehler, die das Programm selbst formuliert (die Einzelheit vom System oder von der Verbindung erscheint, wie sie kommt). Eine Einstellungsdatei mit `pt-br` oder `fr-ca` wird als Portugiesisch bzw. Französisch gelesen; eine mit einer Sprache, die das Programm früher hatte und nicht mehr hat, startet auf Englisch.

## 🧩 Rolle in EH3D

EH3D-DRILLPRO ist ein eigenständiges Programm der EH3D-Familie für Maschinen, deren Steuereinheit verlangt, dass der PC jeden Motorschritt erzeugt. EH3D-ROUTEPRO, sein Geschwister für das Fräsen, verwendet sein Protokoll, seinen Bildschirm und seine Sprachunterstützung wieder. Für die in ZIP-Archiven verpackten Aufträge nutzt es ein Crate von EH3D-COMMON (`eh3d-archive`), das zum Bauen daneben liegen muss; der Excellon-Leser von EH3D-CORE-LIBS könnte später seinen eigenen ersetzen. Die Dateien der Maschine (die Bohrdatei, die HP-GL-Datei, die Werkzeugtabellen und die Maschinenkonfiguration) stammen aus dem Crate `eh3d-bungard-formats` von EH3D-COMMON, das ebenfalls daneben liegen muss.

## 🏛️ Architektur

<p align="center">
  <img src="images/architecture.svg" alt="Architektur von EH3D-DRILLPRO: wer es nutzt, was es enthält und wovon es abhängt" width="100%">
</p>

Wie die Teile dieses Repositorys zusammenpassen: wer es nutzt, was es enthält und wovon es abhängt. Das Bild wird aus `docs/architecture.json` gezeichnet und gegen den Code geprüft.

## 🖼️ Screenshots

<p align="center">
  <img src="images/screens/drillpro-01-main.png" alt="Hauptbildschirm des klassischen Programms" width="80%">
</p>

<p align="center"><em>Die Hauptmaske des klassischen Programms, so wie das eigene Programm der Maschine sie zeichnet: Maßstab, Versatz und Beschnitt, die Vektoren des Auftrags und die Tasten.</em></p>

<p align="center">
  <img src="images/screens/drillpro-02-tools.png" alt="Fenster mit den Werkzeugdaten" width="80%">
</p>

<p align="center"><em>Die Werkzeugdaten: der Zusatzhub, der Vorschub und die Spindeldrehzahl jedes Platzes des Wechslers und wie viel jedes Werkzeug benutzt wurde.</em></p>

<p align="center">
  <img src="images/screens/drillpro-03-config.png" alt="Parameterfenster der Maschine" width="80%">
</p>

<p align="center"><em>Die Parameter der Maschine: die Koordinaten der Dateien, die Sortierung der Löcher, die Geschwindigkeiten, die Rampen, die Korrektur und die Sprache.</em></p>

<p align="center">
  <img src="images/screens/drillpro-04-connection.png" alt="Verbindung zur Maschine mit der Liste der möglichen Wege" width="80%">
</p>

<p align="center"><em>Die Verbindung mit der Maschine: der in der Auswahlliste gewählte Weg und was er braucht (hier der EH3D-Server).</em></p>

## 🚀 Schnellstart

Du brauchst eine stabile Rust-Toolchain.

```bash
cargo build --release --features gui
cargo test --workspace --features gui,console
cargo clippy --workspace --all-targets --features gui,console -- -D warnings
cargo fmt --all --check
python -I tools/ci_validate.py
```

Starten Sie es mit `run.bat` (Windows) oder `./run.sh` (Linux und macOS); beide bauen das Programm bei Bedarf zuerst: `run.bat [DATEI.NCD] [--lang en|es|it|de|fr|pt|zh|ja] [--data DIR] [--dump]`. `--data` ist der Ordner mit `DRILLPRO.DTD` und `DRILLPRO.DCF` (Standard: `testdata/`), `--dump` gibt den Bildschirm als einfachen Text aus. Tasten: `Alt` plus der hervorgehobene Buchstabe öffnet ein Menü, Pfeile bewegen, `Enter` bestätigt, `Esc` geht zurück; die Menüleiste ist auch anklickbar. Chinesisch und Japanisch brauchen eine CJK-Schrift unter den Systemschriften. `--connection FILE` verweist auf eine andere Maschinendatei als die Standarddatei (`%APPDATA%\EH3D\machine.cfg` unter Windows, sonst `~/.config/eh3d/machine.cfg`); ohne Maschinendatei läuft das Programm im Simulator. `--modern` startet statt der klassischen Bildschirme die menügesteuerte Oberfläche. Eine Bohrdatei, die nicht angibt, wie ihre Zahlen geschrieben sind (eine Maschinendatei ohne Kopf, `INCH` allein), wird abgelehnt, bis ein Format gewählt ist: `--drill-format mils|inch-2.4-tz|inch-2.4-lz|metric-3.3-tz|metric-3.3-lz`, gespeichert in `DRILLPRO.FMT` im Datenordner (`ask` hebt die Wahl auf). Die Bildschirme fragen auch danach: wird eine solche Datei abgelehnt, bietet ein Fenster die Formate an und merkt sich das gewählte (Enter allein wählt keines), und das Parameterfenster (`--modern`: `F` in der Konfiguration) ändert es später.

## 🧪 Tests

Die Suite hat 641 Tests (`cargo test --workspace`). Sie prüfen die Dateiformate (die Bohrdatei, die Werkzeugtabelle und die Maschinendatei samt Zurückschreiben), die Auftragsplanung, das Protokoll im Simulator (Bytes, Bewegung, die Referenzfahrt, die Latch-Bits, die Verbindung zum Knoten und das Sicherheitstor, das ohne Scharfschalten nichts bewegt), die klassischen Bildschirme Zelle für Zelle und die Bildschirme in allen acht Sprachen. Die CI führt außerdem `cargo fmt --check` und `cargo clippy` mit Warnungen als Fehlern aus, und `python -I tools/ci_validate.py` prüft Manifest, Versionen, Changelog und die acht READMEs. Eine Fehlersimulation (`eh3d_drillpro_protocol::faulty`) umhüllt den Simulator und lässt die Verbindung absichtlich ausfallen - eine Einheit, die nicht antwortet, eine dauerhaft hohe Fehlerleitung, ein Endschalter, der nie schließt, ein mitten im Lauf gezogenes Kabel, ein nicht lesbarer Status und Bytes, die mit festem Startwert verloren gehen - und die Tests prüfen die Meldung, den Halt und die Wiederherstellung. Sie ist nicht auf einer echten Maschine gelaufen.

Selbsttest für den Tag, an dem das Programm auf die Maschine trifft: `python tools/machine_selftest.py` liest die Maschinendatei (`DRILLPRO.DCF`) und die Werkzeugtabelle und prüft sie gegen das Modell (Geschwindigkeiten gegen die serielle Leitung, Beschleunigung, Anlaufzeit der Spindel, Werkzeugdrehzahlen, Tiefe); `--measure` führt durch eine Messung mit der Stoppuhr und schreibt einen Vorschlag für die Maschinendatei als neue Datei, nie über deine. Er sendet nichts an die Maschine. Seine Tests laufen in der CI (`python -I -m unittest discover -s tools -p "test_*.py"`). Die manuellen Schritte stehen in [docs/HARDWARE_CHECKLIST.md](docs/HARDWARE_CHECKLIST.md).

## 🏗️ Build und Veröffentlichung

Die Version steht in `Cargo.toml` und in `eh3d.project.json`, und jede Version hat ihren Eintrag in [CHANGELOG.md](CHANGELOG.md). Releases werden auf GitHub veröffentlicht.

**Fertige Pakete:** Jede Version enthält ein Paket für Windows (zip), Linux (tar.gz) und macOS (Apple Silicon und Intel, tar.gz) mit dem Programm, der Lizenz und dieser README, jeweils mit der SHA-256-Prüfsumme daneben. Sie werden vom Workflow `Release binaries` dieses Repositorys gebaut. Laden Sie eines von der Releases-Seite herunter; unter Linux braucht das Fenster X11 oder Wayland.

## 📂 Struktur des Repositorys

<p align="center">
  <img src="images/repository-structure.svg" alt="Struktur des Repositorys EH3D-DRILLPRO" width="100%">
</p>

<details>
<summary>Textversion des Baums</summary>

```text
EH3D-DRILLPRO/
├── src/
│   ├── classic/                                 die klassischen Bildschirme, Dialoge und Tasten des MS-DOS-Programms
│   ├── job.rs runner.rs                         die Löcher ordnen und den Auftrag in einem eigenen Thread ausführen
│   ├── app.rs screen.rs textapp.rs              der Textbildschirm mit 80x25 Zeichen und die modernen Menüs
│   ├── eh3dfile.rs                              .eh3d-Projekt: Auftrag hinein, Pläne heraus
│   ├── i18n.rs texts.rs                         die acht Sprachen und ihre Texte
│   ├── gui.rs console.rs bin/                   das Fenster, die Terminal-Version und die ausführbaren Programme
│   ├── server_link.rs cli.rs                    die Verbindung zu EH3D-SERVER und die Befehlszeile
│   ├── lib.rs                                   die Wurzel der Bibliothek
│   ├── crash.rs runlog.rs                       das Protokoll von Abstürzen und Aufträgen
│   ├── drill_format.rs                          das Format einer Bohrdatei ohne Angabe
│   ├── input_guard.rs                           die Grenzen für die gelesenen Dateien
│   ├── dryrun.rs summary.rs                     der Probelauf und die Übersicht vorab
│   ├── hold.rs progress.rs                      die Pause eines Auftrags und sein Fortschritt
│   └── server_wire.rs work_contract.rs          die Serveranfragen und ihr Vertrag
├── protocol/src/
│   ├── safety.rs                                das Tor, das ohne Scharfstellen nichts bewegt
│   ├── motion.rs positioner.rs                  Bewegung in Millimetern mit Rampen
│   ├── execute.rs job.rs                        einen Auftrag in den Byte-Strom umsetzen
│   ├── homing.rs latches.rs faulty.rs           die Referenzfahrt, die Latch-Bits und die absichtlich fehlerhafte Verbindung
│   ├── serial.rs node.rs nullmodem.rs           serielle Schnittstelle, Knoten und Simulator
│   ├── connection.rs tuning.rs                  die Maschinendatei und ihre Abstimmwerte
│   ├── lib.rs                                   die Wurzel der Protokoll-Crate
│   ├── link_auth.rs                             die Antwort auf die Knoten-Herausforderung
│   └── sound.rs                                 die Töne eines Auftrags: Ende, Werkzeug
├── tests/                                       Formate, Planung, die klassischen Bildschirme und die Bildschirme in allen Sprachen
├── docs/                                        die Protokollnotizen, die klassischen Bildschirme, der Verbindungsleitfaden und die Maschinendatei mit allen Werten
├── testdata/                                    kleine Beispieldateien für die Tests
├── config/                                      die Basiskonfiguration, Zeile für Zeile erklärt
├── examples/                                    Beispiele, von einem Loch bis 20000
├── tools/                                       CI-Prüfung, README-Prüfung und Bild-Werkzeuge
├── images/                                      Banner, die beiden Bilder und die Screenshots
├── .github/                                     CI- und Release-Workflows, Vorlagen für Issues und Pull Requests
├── build.sh build.bat                           Build- und Testskripte
├── run.sh run.bat                               starten das Programm
├── eh3d.project.json                            Manifest: Version, Rolle, Reifegrad und Build-Befehl
├── Cargo.toml Cargo.lock                        das Rust-Paket und seine festgelegten Abhängigkeiten
├── rust-toolchain.toml                          die festgelegte Rust-Toolchain
├── CHANGELOG.md                                 was sich in jeder Version geändert hat
├── AGENTS.md                                    die Regeln für alle, die das Repository ändern
├── SECURITY.md SUPPORT.md                       Schwachstellen melden und Fragen stellen
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   Mitwirken, Verhaltenskodex und Lizenz
```

</details>

## 🗺️ Roadmap und bekannte Grenzen

**Bekannte Grenzen heute**

* Auf einer Bungard CCD MTC wurden die Referenzfahrt der drei Achsen, die Bewegungen jeder Achse und ein vollständiger Bohrauftrag ausgeführt. Spindel, Staubsauger, Werkzeugwechsel, Schritte pro Millimeter (nur gegen die Konfiguration des Originals geprüft) und alles andere gelten nicht als erprobt.
* `docs/PROTOCOL.md` führt noch Teile des Protokolls auf, die Hypothesen sind; die Protokollschicht weigert sich, etwas zu bewegen, bevor sie scharf geschaltet wurde.
* Die Dateileser wurden nur mit kleinen, für die Tests geschriebenen Beispieldateien erprobt, nicht mit Dateien von echten Platinen.
* Die Serververbindung (`connection = server`) wurde nur gegen den Simulator geprüft.
* Der Werkzeugwechsler der ATC-Modelle lief noch nicht an einer echten Maschine; die XL-Modelle sind nicht abgedeckt. Chinesisch und Japanisch brauchen eine CJK-Schrift unter den Systemschriften.

**Als Nächstes**

* Die Schritte pro Millimeter, die Spindel, die Sauger-Ausgänge und den Werkzeugwechsel an der Maschine prüfen.
* Die Dateileser mit Dateien von echten Platinen erproben.
* Den Werkzeugwechsler der ATC-Modelle an einer echten Maschine ausprobieren.
* Den eigenen Excellon-Leser durch den von [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS) ersetzen, wenn er bereit ist.

## 🌍 Sprachen

README und Texte gibt es auf Englisch, Spanisch, Französisch, Italienisch, Deutsch, Chinesisch, Japanisch und europäischem Portugiesisch.

## 🔗 Verwandte Projekte

* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): das Geschwister für das Fräsen; es verwendet Protokoll, Bildschirm und Sprachen dieses Projekts
* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): die gemeinsamen Excellon- und G-Code-Leser der Suite
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): der Projektcontainer und die Maschinen-Telemetrietypen der Suite
* [EH3D-NODE-BUNGARD](https://github.com/JuanenRac/EH3D-NODE-BUNGARD): ein ESP32-S3-Knoten (Ethernet oder WLAN), der im Gehäuse der Maschine sitzt, die Schritte über seine eigene serielle Schnittstelle mit dem Timing ausgibt, das ein USB-Adapter nicht halten kann, die Lampen der Maschine liest und den Spindelantrieb steuert; er hat ein eigenes Web-Panel
* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER): das Zentrum der EH3D-Familie: Es nimmt die Aufträge dieses Programms (`connection = server`) und der anderen Clients an und führt sie über den Knoten auf der Maschine aus

## 📚 Dokumentation

* [Protokollnotizen](docs/PROTOCOL.md): was über die Ansteuerung der Steuereinheit bekannt ist und was noch eine Hypothese ist.
* [Verbindung und Abstimmung](docs/CONNECTION.md): die Maschinendatei, die drei Verbindungen und jeder Wert ([Beispiel](docs/machine.cfg.example))
* [Die klassischen Bildschirme](docs/CLASSIC.md): wie die Bildschirme des MS-DOS-Programms nachgebaut und geprüft werden
* [Änderungsprotokoll](CHANGELOG.md)
* [Umfang](docs/SCOPE.md): wofür das Programm da ist, was es nicht tut und was es nie entscheidet.
* [Anforderungen](docs/REQUIREMENTS.md): das Register der Fähigkeiten, der Stand jeder einzelnen und der Test, der sie zeigt.
* [Stand](docs/STATUS.md): was es gibt, was fehlt und was noch offen ist.
* [Noch nicht](docs/NOT_YET.md): gute Ideen, die in dieser Version fehlen.
* [Hinweise zu Drittanbietern](docs/THIRD_PARTY_NOTICES): die Crates, mit denen das Programm gebaut wird, ihre Lizenzen und Urheberrechtshinweise.
* [Regeln für Änderungen am Repository](AGENTS.md): die Regeln für alle, die das Repository ändern.

## 🤝 Mitwirken und Community

* Führe vor einem Pull Request `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --features gui,console -- -D warnings`, `cargo test --workspace` und `python -I tools/ci_validate.py` aus: alles muss bestehen. Siehe [CONTRIBUTING.md](CONTRIBUTING.md) und den [Verhaltenskodex](CODE_OF_CONDUCT.md).
* Das README gibt es in acht Sprachen: Eine Textänderung wird in allen acht Dateien gemacht, und die beiden Bilder werden aus `docs/architecture.json` und `docs/structure.json` mit `tools/make_architecture.py` und `tools/make_structure.py` gezeichnet.
* Beschreibe nicht als auf einer Maschine funktionierend, was nur im Simulator erprobt wurde.
* Melde eine Schwachstelle privat: [SECURITY.md](SECURITY.md). Fragen, Ideen und Meldungen: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LIZENZ

Software: GPL-3.0-or-later. Siehe [LICENSE](LICENSE). Die Hardware-Entwürfe der Suite verwenden die CERN OHL-S.
