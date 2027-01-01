<!-- =============================================================================
EH3D-DRILLPRO
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-DRILLPRO banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-DRILLPRO
<p align="center"><a href="README.md">🇺🇸 English</a> | 🇪🇸 <b>Español</b> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Una reimplementación multiplataforma en Rust del flujo de taladrado del clásico software DOS para máquinas Bungard CCD, con una interfaz de modo texto parecida a la original en ocho idiomas

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.3.8-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Comprobación de honestidad - lo que se ejecuta hoy:** un programa en Rust con interfaz de texto de 80x25 que lee archivos de taladrado Excellon `.NCD`, la tabla de herramientas y la configuración de la máquina, ordena los agujeros, los muestra y ejecuta todo el trabajo **contra un simulador** (por defecto) o, cuando el archivo de la máquina lo indica, **en una máquina real** por el puerto serie del ordenador, un adaptador USB-serie o el EH3D-NODE-BUNGARD. 630 pruebas se ejecutan en un ordenador. En una Bungard CCD MTC real se han probado la referencia de los tres ejes (Z, X e Y hasta sus finales de carrera, con la señal de «los tres en home» de la unidad de control confirmada en directo) y los movimientos de cada eje; **también se ha ejecutado en ella un trabajo de taladrado completo**. El husillo, el aspirador, el cambio de herramienta y los pasos por milímetro (solo contrastados con la configuración del original) no se declaran probados, ni ninguna otra cosa. Por defecto se muestran las pantallas clásicas del programa MS-DOS, comprobadas celda a celda contra el original; `--modern` inicia la interfaz de menús. Se manejan con teclado y ratón, la ventana se puede maximizar (la pantalla escala de 640x400 a 1080p y más), los archivos de configuración y de herramientas se editan y se guardan desde los diálogos, y el botón Info lista las máquinas Bungard CCD y CCD/2 (MTC y ATC soportadas). Una versión de consola (`drillpro-console`) dibuja las mismas pantallas en un terminal, con teclado y ratón y sin sistema de ventanas (SSH, consola de texto, un PC antiguo). Los paquetes de cada release incluyen la configuración básica, explicada línea a línea, y una carpeta `examples` desde un agujero hasta veinte mil. El cambiador de herramienta de los modelos ATC (cambio automático) funciona a partir de una grabación del original y no se ha probado en una máquina real.

---

> **Estado de seguridad (safety) y de seguridad informática:** este programa no es un sistema de seguridad. Con una conexión real (`connection` en el archivo de la máquina) **Iniciar mueve la máquina**: saca la herramienta, mantén una mano en el interruptor de la máquina y ten lista la tecla `Esc`, que detiene el trabajo y apaga los drivers de los motores (en las pantallas clásicas, mientras taladra, el primer `Esc` pausa al acabar el agujero y el segundo detiene). Los finales de carrera los vigila la propia unidad de control de la máquina (para el eje en su tope por sí sola); este software no tiene parada de emergencia propia, y unos bytes de paso o velocidades erróneos pueden llevar la herramienta contra la pieza o la mesa o hacer que los motores pierdan pasos. La capa de protocolo se niega a mover nada hasta que se arma, y el programa la arma en cuanto conecta: una conexión real en el archivo de la máquina es la declaración del operador de que la máquina está lista. Lo que respalda el protocolo es la grabación del programa original en un emulador (las pruebas golden); en una máquina real, solo se declaran probados la referencia, los movimientos de cada eje y un trabajo de taladrado completo. El proyecto es independiente: no lo fabrica, respalda ni da soporte Bungard Elektronik, y los nombres de producto aparecen solo para indicar con qué formatos de archivo y máquinas debe funcionar.

## 📋 De un vistazo

| | |
|---|---|
| Versión | `0.3.8` |
| Madurez | Andamiaje |
| Pruebas | 630 |
| Pila tecnológica | Rust |
| En hardware real | Sí, en una Bungard CCD MTC: la referencia, los movimientos de cada eje y un trabajo completo. Husillo, aspirador, cambio de herramienta y pasos por milímetro no se declaran probados. Sin archivo de máquina se ejecuta en el simulador |

**Ir a:** [Resumen](#-resumen) · [Arquitectura](#-arquitectura) · [Inicio rápido](#-inicio-rápido) · [Pruebas](#-pruebas) · [Estructura](#-estructura-del-repositorio) · [Relacionados](#-proyectos-relacionados)

## 🚦 Estado del proyecto

Cada línea es una parte de este repositorio y la luz dice hasta dónde llega hoy. Se escribe con lo que el repositorio puede demostrar (pruebas, compilaciones, ejecuciones), no con lo previsto.

🟢 Hecho y verificado · 🟡 Funciona, con límites conocidos · 🟠 Hecho a medias o sin verificar · 🔴 Sin hacer o sin funcionar

| Área | Estado | Qué significa aquí |
|---|---|---|
| Software | 🟡 | Un programa en Rust con pantalla de texto de 80x25 lee el archivo de taladros, la tabla de herramientas y el archivo de la máquina, ordena los agujeros y ejecuta el trabajo entero contra un simulador, o en una máquina real si el archivo de la máquina lo indica. |
| Pruebas | 🟡 | Pasan 630 pruebas (`cargo test --workspace`): los formatos, la planificación del trabajo, el protocolo en el simulador y las pantallas en los ocho idiomas. |
| Lectores de archivos | 🟡 | Se leen el archivo de taladros `.NCD`, la tabla de herramientas `DRILLPRO.DTD` y el archivo de la máquina `DRILLPRO.DCF`; solo con pequeños archivos de muestra escritos para las pruebas, no con archivos de placas reales. |
| Protocolo de la máquina | 🟠 | El protocolo de bytes de la unidad de control se reconstruyó por ingeniería inversa y `docs/PROTOCOL.md` aún lista partes que son hipótesis; la capa de protocolo se niega a mover nada hasta que se arma. |
| Interfaz | 🟡 | La pantalla de texto, los menús, el diálogo de archivos y la vista vectorial de los agujeros hablan los ocho idiomas (probado); el chino y el japonés necesitan una fuente CJK en el sistema. |
| Hardware real | 🟠 | En una Bungard CCD MTC se han ejecutado la marcha de referencia de los tres ejes, los movimientos de cada eje y un trabajo de taladrado completo. El husillo, el aspirador, el cambio de herramienta, los pasos por milímetro (solo cotejados con la configuración del original) y cualquier otra cosa no se declaran probados. |
| Seguridad de uso | 🟡 | `Esc` (dos veces en las pantallas clásicas mientras taladra) detiene una bajada o el arranque del husillo en una fracción de segundo y un recorrido largo de X/Y en alrededor de un segundo, y apaga los drivers de los motores, y la propia unidad de control de la máquina vigila los finales de carrera; el software no tiene parada de emergencia propia. |
| Conexión con el servidor | 🟠 | Con `connection = server` el programa envía el trabajo a EH3D-SERVER y sigue su avance; este camino solo se ha ejercitado contra el simulador. |
| Paquetes listos para usar | 🟡 | La primera versión publicada lleva paquetes para Windows, Linux y macOS (Apple silicon e Intel), cada uno con su SHA-256, generados por el flujo de publicación. |
| Documentación | 🟡 | README en ocho idiomas, las notas del protocolo con lo que aún es hipótesis y la guía del archivo de la máquina con cada valor de ajuste. |

## 🎯 Resumen

* Los **lectores de archivos**: archivos de taladrado Excellon `.NCD` (con o sin la cabecera `M48`, coordenadas modales, unidades imperiales de 1 mil), la tabla de herramientas `DRILLPRO.DTD` y la configuración de la máquina `DRILLPRO.DCF`.
* El **planificador del trabajo**: ordena los agujeros (como en el archivo, primero X, primero Y o camino más corto) y los mantiene agrupados por herramienta.
* La **interfaz**: una pantalla de modo texto de 80x25 con colores CGA, menús, un diálogo de archivos y una vista vectorial de los agujeros, mostrada en una ventana. Habla inglés, español, italiano, alemán, francés, portugués, chino y japonés: elige el idioma en el menú o arranca con `--lang`.
* El **protocolo de la máquina** (`protocol/`, crate `eh3d-drillpro-protocol`): una biblioteca sin interfaz: transporte de bytes (puerto serie o simulador), planificación de movimiento en milímetros con rampas de aceleración y una compuerta de seguridad que rechaza el movimiento hasta que se arma.
* El **simulador**: el trabajo completo se ejecuta hasta el final sin hardware; las pruebas lo usan.
* Las **máquinas**: las que llevan una central por puerto serie que usaba el software de MS-DOS 4.6: Bungard CCD MTC y CCD/2 MTC (cambio de herramienta manual; la CCD/2 tiene la mesa más pequeña de 325 x 270 mm). El tamaño de la mesa y demás constantes salen del archivo de configuración de la máquina. Solo se ha probado en una CCD MTC, y las salidas del taladro (husillo) y de la activación de la aspiradora todavía no se han probado. Los dos modelos ATC (CCD ATC y CCD/2 ATC, cambio automático) también están cubiertos, mediante la barra del cambiador de herramienta del archivo de la máquina; los cambios de herramienta siguen una grabación del original y no se han probado en una máquina real. Los modelos XL y las máquinas posteriores llevan unidad de control y software modernos propios y no están cubiertos.
* El **archivo de la máquina** (`machine.cfg`, compartido por DRILLPRO y ROUTEPRO): cómo llega el trabajo a la máquina (`demo` simulador, `rs232` el puerto serie del propio ordenador, `usb` un adaptador USB-serie o `node` el EH3D-NODE-BUNGARD por la red) y, un valor por línea, todo lo afinado en una máquina real: velocidades y rampas de búsqueda, el salto de calibración, los límites de los motores. Dos de sus valores: `server_max_answer_mib` (8 por defecto, de 1 a 256) es lo máximo que el programa lee de una respuesta del servidor, y `level_max_lift_mm` (2 por defecto, de 0,1 a 20) es lo máximo que la corrección de un mapa de alturas puede subir o bajar Z en cualquier punto de una ruta; un mapa que pide más se rechaza. Los trabajos lanzados directamente a una máquina desde este ordenador quedan apuntados en `eh3d-jobs.log`, en la carpeta de datos, al empezar y al terminar (`job_log`, encendido por defecto).
* Un trabajo se puede poner en pausa: se detiene al acabar el taladro o tramo en curso, con el cabezal separado de la placa (`P` en las pantallas de menús, `Esc` en las clásicas, donde `Cont.` sigue); con `pause_spindle = stop` además se para el husillo y se pide otra confirmación antes de mover el cabezal. Un trabajo de EH3D-SERVER no se puede pausar desde aquí, y parar funciona en cualquier momento como antes.
* La **referencia**: Z sube hasta su final de carrera, luego X e Y, y después un salto de calibración suave. La unidad de control indica «los tres ejes en home» por la línea RI, que el programa vigila; con la máquina aparcada se salta las búsquedas, separa X e Y 10 mm de sus finales de carrera y los busca de nuevo, así los ve llegar en directo.
* **Movimiento estable**: los movimientos salen como un único flujo continuo cuyas posiciones de byte llevan el tiempo (un adaptador USB entrega los bytes a ráfagas si no), Z se mueve byte a byte, y una parada cancela el trabajo y apaga los drivers de los motores: un movimiento de Z o el arranque del husillo se corta a medias, en una fracción de segundo, y un movimiento de X/Y enviado como un flujo único termina antes el tramo ya enviado (alrededor de un segundo).
* **Un plan sobre el papel, sin máquina** (`drillpro-plan ARCHIVO.NCD [--data DIR] [--lang CÓDIGO]`): calcula lo que haría un trabajo con los mismos agujeros, herramientas, almacén y archivo de máquina que usa un inicio, e imprime los agujeros, las herramientas, los pasos del plan, los agujeros dejados fuera, hasta dónde llega cada eje, el tiempo, las comprobaciones del trabajo y el veredicto frente al recorrido. No se conecta ni se envía nada. Los planes de los archivos de ejemplo están guardados en `tests/golden/` y una prueba los compara, de modo que un cambio que mueva un paso, un tiempo o una comprobación se nota.
* **Las opciones del formulario en el plan sobre el papel, y los agujeros taladrados dos veces:** `drillpro-plan` admite además `--sort none|x|y|special`, `--from N` y `--to N` (los vectores del archivo, contados desde 1), `--skip-tool T` (las veces que haga falta), `--skip-duplicates`, `--per-tool` (una línea por herramienta con sus agujeros y el recorrido de la broca) y `--check` (el código de salida es 1 cuando el plan se sale del recorrido de la máquina). Un archivo que taladra un agujero dos veces (la misma herramienta en el mismo sitio) lo dice al cargarse; `--skip-duplicates` (la opción de trabajo `skip_duplicates`, apagada por defecto) deja fuera las repeticiones y el plan las cuenta (`repeats left out`).
* **El proyecto de la suite (`.eh3d`)** (`src/eh3dfile.rs`): `drillpro-plan project info FILE.eh3d` muestra las capas del trabajo (la rama `manufacturing/`, un paquete `.eh3dproj`) y los planes guardados en el proyecto, y termina con el código 1 cuando están desactualizados; `drillpro-plan project plan FILE.eh3d [--layer NAME]` planifica cada capa de taladrado del trabajo (o la que se nombre) y guarda cada plan solo en la rama `drillpro/`, con una copia de la capa y el contenido de la rama de la que salió. La ventana y la versión de terminal abren un archivo `.eh3d` y, cuando su trabajo tiene más de una capa de taladrado, preguntan cuál abrir en vez de tomar la primera (`--layer NAME` lo responde desde la línea de órdenes, también para un archivo ZIP con varios archivos de taladros); la pantalla dice qué capa de cuántas está abierta y cuáles no se taladran con ella, también al acabar un trabajo en una máquina real, dice cuándo los planes están desactualizados, y `Ctrl+S` guarda el plan de esa capa. No se hace ningún archivo para la máquina. Probado con archivos inventados, sin pantalla; ninguna persona lo ha probado. Cuando guardar un plan quitaría una firma del proyecto o de su rama, las pantallas preguntan antes, con `No` como respuesta de `Intro`, y no escriben nada si no se acepta. Un proyecto que otro programa guardó después de abrirlo o de guardar en él no se sobrescribe, tampoco si lo guardó mientras esperaba una pregunta: las pantallas lo dicen en los ocho idiomas y ofrecen volver a leerlo, guardar el plan en una copia con otro nombre o cerrar; `drillpro-plan project plan` también lo rechaza.
* **Códigos de salida** (`src/bin/drillpro_plan.rs`): `drillpro-plan` termina con `0` cuando la ejecución fue bien, con `1` cuando una comprobación no se supera (`--check` con un plan fuera del recorrido, planes de un proyecto desactualizados) o el trabajo no pudo hacerse (un archivo que no está o no se puede leer), y con `2` cuando la línea de órdenes se usó mal (una opción o una orden que no existe, un valor que falta o no es válido); qué comprobación falló lo dice el mensaje, no el código. `--machines` y `--server-status` siguen los mismos códigos: `1` cuando el archivo de la máquina no se puede leer o el servidor no responde, `2` cuando el archivo de la máquina no tiene servidor al que preguntar.
* El **husillo**: por defecto el de la propia central (sus bits de latch, hasta 60000 rpm); con `spindle = node` en el archivo de la máquina el trabajo se lo pide al EH3D-NODE-BUNGARD (un variador de frecuencia en las salidas del nodo, cualquier velocidad hasta el máximo del nodo, parado en cualquier parada). Con un nodo los programas leen además los LED de la máquina, así cada eje que llega a home se ve en directo sin leer la línea de home en mitad del flujo.
* La **conexión al servidor** (`connection = server` en el archivo de la máquina, con `server_address`, `server_token` y `server_machine`): en vez de manejar la máquina él mismo, el programa envía el trabajo al [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER), que lo planifica con las constantes de la máquina, lo ejecuta a través del nodo de la máquina y le cuenta al programa cómo va; el programa muestra el avance y responde a los diálogos como siempre, `Esc` detiene el trabajo en el servidor, y cerrar el programa no lo detiene.
* **Lo que el servidor añade a la pantalla de ejecución:** un trabajo en el servidor muestra, bajo el progreso, los excesos del husillo que el servidor recortó (con el interruptor del husillo de la máquina en `warn`; con `reject` el servidor rechaza el trabajo y dice por qué) y, si la máquina tiene el nodo de un cabezal de taladro, las vueltas del husillo y su temperatura.
* Los **archivos de trabajo, la ventana Offset y la simulación**: un trabajo puede ir empaquetado en un archivo ZIP (la ventana Select File entra en él y `drillpro JOB.ZIP` carga su primer archivo de taladrado); la flecha junto al nombre del archivo lista los patrones `*.NCD`, `*.ZIP` y `*.*`; los botones Load de las ventanas de herramientas y de configuración eligen el archivo que se carga; en una máquina real la ventana Offset hace el home, sigue cada movimiento de la ventana y vuelve a hacer el home; y el trabajo simulado tarda lo que tardaría la máquina.
* Los **sonidos**: `sound_finish` y `sound_tool_change` en el archivo de la máquina son cada uno off (lo normal), `default` (un tono que hace el programa) o la ruta de un archivo WAV propio; el primero suena cuando un trabajo termina solo, el segundo cuando la máquina pide una herramienta. `sound_check_ok` y `sound_check_bad` hacen lo mismo para la comprobación visual de la placa con la cámara del cabezal (apagados por defecto; una voz dice que la comprobación es correcta o no es correcta).
* **Varias máquinas y estaciones**: con `connection = server`, `drillpro --machines` lista todas las máquinas del servidor, agrupadas por estación, con lo que hace cada una, su trabajo y los trabajos listos (el servidor responde por todas a la vez), y `drillpro --machine ID` envía los trabajos de este programa a esa máquina en lugar de la del archivo de máquina; las máquinas trabajan a la vez, un trabajo en cada una.
* **El enlace con el servidor es el de la suite:** el programa habla con el servidor EH3D a través de `eh3d-serverclient` de EH3D-COMMON, el cliente de todos los programas de máquina. Cada petición tiene un límite de tiempo y reintentos con pausas crecientes, una petición que crea un trabajo nunca se envía dos veces y las negativas del servidor se explican por su código en el idioma del sistema. El archivo de máquina admite `server_timeout_s` (1 a 120, 15 por defecto), `server_retries` (0 a 5, 2 por defecto) y `server_mdns` (`off` por defecto) además de `server_address`, `server_token`, `server_machine` y `server_max_answer_mib`. `drillpro --server-status` pregunta al servidor cómo está y muestra las métricas del enlace (peticiones, reintentos, latencia). Un servidor escrito `https://` solo se usa con el certificado guardado en `server_tls_pin`.
* **La conexión elegida en la ventana Config:** un desplegable con las cinco formas en que el trabajo llega a la máquina (el simulador, el puerto serie, un adaptador USB, el nodo EH3D y el servidor EH3D) y, debajo, lo que necesita cada una: un puerto, una dirección y un token, una máquina del servidor; lo elegido se comprueba, se aplica con OK y se escribe en el archivo de máquina sin tocar el resto de sus líneas.
* **Un cursor que parpadea:** el cursor de un campo numérico o de texto que se edita parpadea (medio segundo encendido, medio segundo apagado), como en las pantallas que sigue.
* **Paneles con muescas y trabajos que siguen:** un panel puede llevar muescas en el exterior (cuántas, de qué ancho, dónde) y un trabajo puede dejar fuera los agujeros ya hechos, de modo que sigue tras una parada; la ventana se abre maximizada.
* **Una mesa que no es plana, avisos hablados y el nodo del cabezal de taladro:** las opciones de un trabajo pueden llevar el mapa de alturas de la mesa, y cada agujero se hace a la misma profundidad en la placa esté la mesa alta o baja (sin mapa no cambia nada); el sonido del fin del trabajo y de la petición de herramienta puede ser una voz (`sound_finish = voice:es:f`) de la carpeta `voices` junto al programa; y el archivo de máquina puede nombrar el nodo del cabezal de taladro (`head_node`, `head_address`, `head_token`, `head_certificate`, `head_camera`) para la interfaz moderna.
* **El token del nodo nunca viaja:** con `connection = node` el programa responde al reto del nodo con la prueba HMAC de `node_token` y sella cada orden posterior con una clave de la sesión y un contador, de modo que quien escuche la red no puede leer el token ni repetir una orden. Un nodo cuyo firmware aún no pide la prueba se rechaza salvo que el archivo de la máquina diga `node_plain_token = on` (apagado por defecto; entonces el token va en claro).
* **Un resumen antes de empezar y una simulación en seco:** antes de que un trabajo mueva una máquina real se sigue el plan exacto sobre el papel, como lo leen los pasos de la controladora, y una ventana muestra qué hace el trabajo, cuánto tarda, hasta dónde llega cada eje y qué parece mal en el archivo (un trabajo minúsculo o lejos de la esquina, mayor que la mesa o estirado por una escala distinta de 1); el trabajo empieza solo si se acepta. Un plan que sacaría un eje de su recorrido se rechaza (`dry_run = reject`, por defecto) o solo se avisa (`warn`). Lo ajustan `confirm_start`, `dry_run_margin_mm`, `sanity_tiny_mm` y `sanity_far_mm` del archivo de la máquina. La medida y el resumen vienen de `eh3d-summary` en EH3D-COMMON, de modo que todos los programas dicen lo mismo.
* **Progreso por tiempo y tiempo restante:** la ventana de un trabajo muestra qué parte está hecha según el tiempo que tardan los pasos en la máquina (las referencias, los movimientos largos y las esperas pesan lo que duran; no todo cuenta como un agujero) y el tiempo que falta; los agujeros hechos salen de marcas que lleva el propio plan.

### 🆚 El original y esta versión

El original es el programa cerrado para MS-DOS de Bungard que maneja las máquinas CCD. Esta versión está escrita de nuevo a partir de grabaciones de lo que hace el original (sus pantallas, sus archivos y lo que envía a la unidad de control); no lleva código del original. Lo que es igual y lo que es distinto:

| Aspecto | Original (MS-DOS) | Esta versión |
|---|---|---|
| Equipo | Solo un PC con MS-DOS (o un emulador) | Windows, Linux y macOS, 32 y 64 bits; una versión de consola para SSH y PCs antiguos |
| Pantallas | Modo texto 80x25 | Las mismas pantallas clásicas por defecto, comprobadas celda a celda con el original, con ratón y una ventana que escala de 640x400 a 1080p y más; `--modern` ofrece una interfaz con menús y EH3D-BUNGARD-GUI una gráfica |
| Idiomas | El del programa | Ocho: inglés, español, italiano, alemán, francés, portugués, chino y japonés, que se cambian desde el menú o con `--lang` |
| Paneles | Copias de la placa en la mesa | Copias de la placa sobre la mesa; un trabajo interrumpido a medias puede seguir por el agujero siguiente |
| Enlace con la máquina | El puerto serie del equipo hacia la unidad de control | El simulador por defecto; en una máquina real el puerto serie, un adaptador USB serie, el EH3D-NODE-BUNGARD por la red o el EH3D-SERVER, elegido en un desplegable de la ventana Config |
| Añadidos | Ninguno de estos | Un simulador que ejecuta un trabajo entero, sonidos para el fin del trabajo y para la petición de herramienta, varias máquinas a la vez con el servidor, archivos ZIP de trabajo, contornos DXF y Gerber, un cursor parpadeante y un conjunto de pruebas que corre en cada cambio |
| Código y licencia | Cerrado, propietario | Código abierto (GPL-3.0-or-later), escrito en Rust |
| Madurez | Años de uso en máquinas reales | Mucho más joven: en una Bungard CCD MTC se han ejecutado el recorrido de referencia, los movimientos de cada eje y un trabajo de taladrado completo; husillo, aspirador, cambio de herramienta y pasos por milímetro no se declaran probados |
* **Ocho idiomas:** las pantallas de texto, los menús y los diálogos hablan inglés, español, italiano, alemán, francés, portugués de Portugal, chino y japonés, y también los fallos que el propio programa redacta (el detalle que da el sistema o el enlace se muestra tal como llega). Un archivo de ajustes que nombra `pt-br` o `fr-ca` se lee como portugués o francés; uno que nombra un idioma que el programa tenía y ya no tiene arranca en inglés.

## 🧩 Papel en EH3D

EH3D-DRILLPRO es un programa independiente de la familia EH3D para máquinas cuya unidad de control necesita que el PC genere cada paso de motor. EH3D-ROUTEPRO, su hermano de fresado, reutiliza su protocolo, su pantalla y su soporte de idiomas. Para los trabajos empaquetados en archivos ZIP usa un crate de EH3D-COMMON (`eh3d-archive`), que tiene que estar a su lado para compilar; el lector Excellon de EH3D-CORE-LIBS podría sustituir al suyo más adelante. Los archivos de la máquina (el de taladrado, el HP-GL, las tablas de herramientas y la configuración de la máquina) vienen del crate `eh3d-bungard-formats` de EH3D-COMMON, que también tiene que estar a su lado.

## 🏛️ Arquitectura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitectura de EH3D-DRILLPRO: quién lo usa, qué contiene y de qué depende" width="100%">
</p>

Cómo encajan las partes de este repositorio: quién lo usa, qué contiene y de qué depende. La imagen se dibuja desde `docs/architecture.json` y se comprueba contra el código.

## 🖼️ Capturas de pantalla

<p align="center">
  <img src="images/screens/drillpro-01-main.png" alt="Pantalla principal del programa clásico" width="80%">
</p>

<p align="center"><em>La pantalla principal del programa clásico, como la dibuja el programa propio de la máquina: la escala, el desplazamiento y el recorte, los vectores del trabajo y los botones.</em></p>

<p align="center">
  <img src="images/screens/drillpro-02-tools.png" alt="Ventana de datos de herramientas" width="80%">
</p>

<p align="center"><em>Los datos de herramientas: la carrera extra, el avance y la velocidad del husillo de cada posición del cambiador, y cuánto se ha usado cada herramienta.</em></p>

<p align="center">
  <img src="images/screens/drillpro-03-config.png" alt="Ventana de parámetros de la máquina" width="80%">
</p>

<p align="center"><em>Los parámetros de la máquina: las coordenadas de los archivos, la ordenación de los agujeros, las velocidades, las rampas, la corrección y el idioma.</em></p>

<p align="center">
  <img src="images/screens/drillpro-04-connection.png" alt="Conexión con la máquina, con la lista de las formas de llegar a ella" width="80%">
</p>

<p align="center"><em>La conexión con la máquina: la forma elegida en el desplegable y lo que necesita (aquí el servidor EH3D).</em></p>

## 🚀 Inicio rápido

Necesitas una cadena de herramientas de Rust estable.

```bash
cargo build --release --features gui
cargo test --workspace --features gui,console
cargo clippy --workspace --all-targets --features gui,console -- -D warnings
cargo fmt --all --check
python -I tools/ci_validate.py
```

Ejecútalo con `run.bat` (Windows) o `./run.sh` (Linux y macOS); ambos compilan antes el programa si hace falta: `run.bat [ARCHIVO.NCD] [--lang en|es|it|de|fr|pt|zh|ja] [--data DIR] [--dump]`. `--data` es la carpeta con `DRILLPRO.DTD` y `DRILLPRO.DCF` (por defecto: `testdata/`) y `--dump` imprime la pantalla como texto plano. Teclas: `Alt` más la letra resaltada abre un menú, las flechas mueven, `Enter` acepta, `Esc` vuelve; también se puede pulsar la barra de menús. El chino y el japonés necesitan una fuente CJK entre las del sistema. `--connection FILE` indica otro archivo de máquina distinto del predeterminado (`%APPDATA%\EH3D\machine.cfg` en Windows, `~/.config/eh3d/machine.cfg` en el resto); sin archivo de máquina el programa se ejecuta en el simulador. `--modern` inicia la interfaz de menús en lugar de las pantallas clásicas. Un archivo de taladros que no declara cómo están escritos sus números (un archivo de máquina sin cabecera, `INCH` solo) se rechaza hasta que se elige un formato: `--drill-format mils|inch-2.4-tz|inch-2.4-lz|metric-3.3-tz|metric-3.3-lz`, guardado en `DRILLPRO.FMT` de la carpeta de datos (`ask` quita la elección). Las pantallas también lo piden: al rechazar uno de esos archivos, una ventana ofrece los formatos y guarda el elegido (Intro solo no elige ninguno), y la ventana de parámetros (`--modern`: `F` en la configuración) lo cambia después.

## 🧪 Pruebas

La suite tiene 630 pruebas (`cargo test --workspace`). Comprueban los formatos de archivo (el archivo de taladros, la tabla de herramientas y el archivo de la máquina, y su escritura de vuelta), la planificación del trabajo, el protocolo en el simulador (bytes, movimiento, la marcha de referencia, los bits de enclavamiento, el enlace con el nodo y la compuerta de seguridad que se niega a mover hasta que se arma), las pantallas clásicas celda a celda y las pantallas en los ocho idiomas. La CI también ejecuta `cargo fmt --check` y `cargo clippy` con las advertencias como errores, y `python -I tools/ci_validate.py` comprueba el manifiesto, las versiones, el registro de cambios y los ocho README. Una simulación de fallos (`eh3d_drillpro_protocol::faulty`) envuelve el simulador y hace fallar el enlace a propósito - una unidad que no responde, una línea de fallo fija en alto, un final de carrera que nunca cierra, un cable desenchufado a mitad de una ejecución, un estado que no se puede leer y bytes perdidos con semilla fija - y las pruebas comprueban el mensaje, la parada y la recuperación. No se ha ejecutado en una máquina real.

Autotest para el día en que el programa se encuentre con la máquina: `python tools/machine_selftest.py` lee el archivo de la máquina (`DRILLPRO.DCF`) y la tabla de herramientas y los comprueba con el modelo (velocidades frente a la línea serie, aceleración, tiempo de arranque del husillo, velocidades de las herramientas, profundidad); `--measure` guía una medición con cronómetro y escribe una propuesta de archivo de máquina como archivo nuevo, nunca sobre el tuyo. No envía nada a la máquina. Sus pruebas se ejecutan en la CI (`python -I -m unittest discover -s tools -p "test_*.py"`). Los pasos manuales están en [docs/HARDWARE_CHECKLIST.md](docs/HARDWARE_CHECKLIST.md).

## 🏗️ Compilación y publicación

La versión vive en `Cargo.toml` y en `eh3d.project.json`, y cada versión tiene su entrada en [CHANGELOG.md](CHANGELOG.md). Las versiones se publican en GitHub.

**Paquetes ya compilados:** cada versión publicada lleva un paquete para Windows (zip), Linux (tar.gz) y macOS (Apple silicon e Intel, tar.gz) con el programa, la licencia y este README, cada uno con su SHA-256 al lado. Los construye el workflow `Release binaries` de este repositorio. Descarga uno desde la página de Releases; en Linux la ventana necesita X11 o Wayland.

## 📂 Estructura del repositorio

<p align="center">
  <img src="images/repository-structure.svg" alt="Estructura del repositorio EH3D-DRILLPRO" width="100%">
</p>

<details>
<summary>Versión en texto del árbol</summary>

```text
EH3D-DRILLPRO/
├── src/
│   ├── classic/                                 las pantallas, diálogos y teclas clásicos del programa de MS-DOS
│   ├── job.rs runner.rs                         ordenar los taladros y ejecutar el trabajo en su propio hilo
│   ├── app.rs screen.rs textapp.rs              la pantalla de texto de 80x25 y los menús modernos
│   ├── eh3dfile.rs                              proyecto .eh3d: entra el trabajo, salen planes
│   ├── i18n.rs texts.rs                         los ocho idiomas y sus textos
│   ├── gui.rs console.rs bin/                   la ventana, la versión de terminal y los ejecutables
│   ├── server_link.rs cli.rs                    el enlace con EH3D-SERVER y la línea de órdenes
│   ├── lib.rs                                   la raíz de la biblioteca
│   ├── crash.rs runlog.rs                       el registro de fallos y de trabajos lanzados
│   ├── drill_format.rs                          el formato de un archivo de taladros sin formato
│   ├── input_guard.rs                           los límites de los archivos que se leen
│   ├── dryrun.rs summary.rs                     la prueba en seco y el resumen previo
│   ├── hold.rs progress.rs                      la pausa de un trabajo y su progreso
│   └── server_wire.rs work_contract.rs          las peticiones al servidor y su contrato
├── protocol/src/
│   ├── safety.rs                                la compuerta que impide mover hasta armar
│   ├── motion.rs positioner.rs                  movimiento en milímetros con rampas
│   ├── execute.rs job.rs                        convertir un trabajo en el flujo de bytes
│   ├── homing.rs latches.rs faulty.rs           la marcha de referencia, los bits de enclavamiento y el enlace que falla a propósito
│   ├── serial.rs node.rs nullmodem.rs           puerto serie, nodo y simulador
│   ├── connection.rs tuning.rs                  el archivo de la máquina y sus valores de ajuste
│   ├── lib.rs                                   la raíz del crate del protocolo
│   ├── link_auth.rs                             la respuesta al desafío del nodo
│   └── sound.rs                                 los sonidos de un trabajo: fin y herramienta
├── tests/                                       formatos, planificación, pantallas clásicas y pantallas en todos los idiomas
├── docs/                                        las notas del protocolo, las pantallas clásicas, la guía de conexión y el archivo de la máquina con todos sus valores
├── testdata/                                    pequeños archivos de muestra escritos para las pruebas
├── config/                                      la configuración básica, explicada línea a línea
├── examples/                                    ejemplos, de un agujero a 20000
├── tools/                                       comprobación de CI, del README y herramientas de imágenes
├── images/                                      banner, las dos imágenes y las capturas de pantalla
├── .github/                                     flujos de CI y de publicación, plantillas de issues y pull requests
├── build.sh build.bat                           scripts de compilación y pruebas
├── run.sh run.bat                               arrancan el programa
├── eh3d.project.json                            manifiesto: versión, rol, madurez y comando de compilación
├── Cargo.toml Cargo.lock                        el paquete de Rust y sus dependencias fijadas
├── rust-toolchain.toml                          la toolchain de Rust fijada
├── CHANGELOG.md                                 qué cambió en cada versión
├── AGENTS.md                                    las reglas para quien cambie el repositorio
├── SECURITY.md SUPPORT.md                       cómo informar de una vulnerabilidad y dónde preguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   cómo contribuir, el código de conducta y la licencia
```

</details>

## 🗺️ Hoja de ruta y límites conocidos

**Límites conocidos hoy**

* En una Bungard CCD MTC se han ejecutado la marcha de referencia de los tres ejes, los movimientos de cada eje y un trabajo de taladrado completo. El husillo, el aspirador, el cambio de herramienta, los pasos por milímetro (solo comprobados contra la configuración del original) y cualquier otra cosa no se declaran probados.
* `docs/PROTOCOL.md` todavía lista partes del protocolo que son hipótesis; la capa de protocolo se niega a mover nada hasta que se arma.
* Los lectores de archivos solo se han probado con pequeños archivos de muestra escritos para las pruebas, no con archivos de placas reales.
* La conexión con el servidor (`connection = server`) solo se ha ejercitado contra el simulador.
* El cambiador de herramienta de los modelos ATC no se ha probado en una máquina real; los modelos XL no están cubiertos. El chino y el japonés necesitan una fuente CJK entre las del sistema.

**Siguiente**

* Comprobar en la máquina los pasos por milímetro, el husillo, las salidas del aspirador y el cambio de herramienta.
* Probar los lectores de archivos con archivos de placas reales.
* Probar el cambiador de herramienta de los modelos ATC en una máquina real.
* Sustituir su propio lector de Excellon por el de [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS) cuando esté listo.

## 🌍 Idiomas

El README y los textos existen en inglés, español, francés, italiano, alemán, chino, japonés y portugués de Portugal.

## 🔗 Proyectos relacionados

* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): el hermano de fresado; usa el protocolo, la pantalla y los idiomas de este proyecto
* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): los lectores Excellon y de G-code compartidos de la suite
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): el contenedor de proyecto y los tipos de telemetría de máquina de la suite
* [EH3D-NODE-BUNGARD](https://github.com/JuanenRac/EH3D-NODE-BUNGARD): un nodo ESP32-S3 (Ethernet o Wi-Fi) que va en la caja de la máquina, saca los pasos por su propio puerto serie con la temporización que un adaptador USB no puede mantener, lee los LED de la máquina y maneja el variador del husillo; tiene su propio panel web
* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER): el centro de la familia EH3D: recibe los trabajos de este programa (`connection = server`) y de los demás clientes, y los ejecuta en la máquina a través de su nodo

## 📚 Documentación

* [Notas del protocolo](docs/PROTOCOL.md): lo que se sabe de cómo se maneja la unidad de control y lo que sigue siendo una hipótesis.
* [Conexión y ajuste](docs/CONNECTION.md): el archivo de la máquina, las tres conexiones y cada valor ([ejemplo](docs/machine.cfg.example))
* [Las pantallas clásicas](docs/CLASSIC.md): cómo se reproducen y se comprueban las pantallas del programa de MS-DOS
* [Registro de cambios](CHANGELOG.md)
* [Alcance](docs/SCOPE.md): para qué sirve el programa, qué no hará y qué no decide nunca.
* [Requisitos](docs/REQUIREMENTS.md): el registro de capacidades, el estado de cada una y la prueba que la muestra.
* [Estado](docs/STATUS.md): qué existe, qué falta y qué sigue abierto.
* [Todavía no](docs/NOT_YET.md): buenas ideas que quedan fuera de esta versión.
* [Avisos de terceros](docs/THIRD_PARTY_NOTICES): las bibliotecas con las que se compila el programa, sus licencias y sus avisos de derechos de autor.
* [Reglas para cambiar el repositorio](AGENTS.md): las reglas para quien cambie el repositorio.

## 🤝 Contribuir y comunidad

* Antes de una pull request ejecuta `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --features gui,console -- -D warnings`, `cargo test --workspace` y `python -I tools/ci_validate.py`: todo debe pasar. Consulta [CONTRIBUTING.md](CONTRIBUTING.md) y el [código de conducta](CODE_OF_CONDUCT.md).
* El README existe en ocho idiomas: un cambio en el texto se hace en los ocho archivos, y las dos imágenes se dibujan a partir de `docs/architecture.json` y `docs/structure.json` con `tools/make_architecture.py` y `tools/make_structure.py`.
* No describas como funcionando en una máquina lo que solo se ha probado en el simulador.
* Informa de una vulnerabilidad en privado: [SECURITY.md](SECURITY.md). Preguntas, ideas e informes: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCIA

Software: GPL-3.0-or-later. Véase [LICENSE](LICENSE). Los diseños de hardware de la suite usan CERN OHL-S.
