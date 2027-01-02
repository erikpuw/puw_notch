<p align="center">
  <img src="assets/puw_1024.png" width="96" alt="Icono de PUW Notch">
</p>

<h1 align="center">PUW Notch</h1>

<p align="center"><b>Un notch estilo Dynamic Island para Windows.</b></p>

<p align="center">
  Música, tareas, notificaciones, clima, calendario y un pequeño robot en el borde superior de la pantalla.<br>
  Gratis, de código abierto y escrito en Rust.
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <b>Español</b> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.ru.md">Русский</a> · <a href="README.fr.md">Français</a> · <a href="https://github.com/erikpuw/puw_notch/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puw_notch?label=%C3%9Altima%20versi%C3%B3n" alt="Última versión" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.gif" width="100%" alt="Dos escritorios lado a lado, con cristal esmerilado a la izquierda y desactivado a la derecha: el notch se abre al pasar el cursor y recorre sus diez páginas"></p>

<p align="center"><sub>El mismo notch, dos estilos: cristal esmerilado (por defecto) a la izquierda y negro sólido a la derecha. Cambia en Ajustes > Aspecto.</sub></p>

> Descarga PUW Notch solo desde este repositorio ([github.com/erikpuw/puw_notch](https://github.com/erikpuw/puw_notch)) en [Releases](https://github.com/erikpuw/puw_notch/releases). Copias de otros sitios podrían estar modificadas.

[Instalar](#instalar) · [Cristal](#cristal) · [Qué hace](#qué-hace) · [Diez páginas](#diez-páginas) · [Memoria y CPU](#memoria-y-cpu) · [Conectar apps IA](#conectar-apps-ia-opcional) · [Compilar](#compilar)

## Instalar

Descarga `puw-notch-setup-*-x64.exe` (~1,2 MB) desde la [última versión](https://github.com/erikpuw/puw_notch/releases/latest) y ejecútalo. Si PUW Notch ya está abierto, ciérralo primero con clic derecho en el icono de la bandeja y Salir.

<details>
<summary>¿Windows muestra un aviso al abrirlo por primera vez?</summary>

La app aún no tiene firma digital, así que Windows puede pedir confirmación antes de abrirla:

- SmartScreen ("Windows protegió su PC"): pulsa Más información y luego Ejecutar de todas formas.
- Archivo marcado como descargado: haz clic derecho en el archivo, abre Propiedades, marca Desbloquear y pulsa Aceptar.
- Control inteligente de aplicaciones (Windows 11 muestra "Aplicación bloqueada"): Windows no permite excepciones por app aquí, así que PUW Notch solo funciona con esta opción desactivada (Configuración > Privacidad y seguridad > Seguridad de Windows > Control de aplicaciones y navegador > Configuración de Control inteligente de aplicaciones). Desactivarlo reduce la protección general del equipo, así que considéralo antes de cambiarlo. Una compilación propia tampoco lleva firma y puede recibir el mismo bloqueo.

</details>

## Cristal

El notch deja entrever el escritorio. El cristal esmerilado desenfoca lo que hay detrás, mientras que Liquid Glass además curva la imagen en el borde como una lente.

<p align="center"><img src="assets/readme/glass.gif" width="100%" alt="Primer plano de la esquina del notch: las formas detrás se suavizan con cristal esmerilado a la izquierda y se curvan en el borde con Liquid Glass a la derecha"></p>

Elige un estilo en Ajustes > Aspecto. El cristal esmerilado viene activo por defecto en tres tonos (Windows, Claro u Oscuro). También hay una opción Plana que mantiene el desenfoque sin borde.

<table>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-raised.png" alt="Esquina del cristal elevado con un fino borde claro"><br><b>Elevado (por defecto)</b><br>Cristal esmerilado con un fino borde de luz alrededor.</td>
<td width="50%" valign="top"><img src="assets/readme/look-black.png" alt="Esquina del notch negro sólido sin cristal"><br><b>Negro sólido</b><br>Sin efecto de cristal. El panel se mantiene negro sobre cualquier fondo.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/look-liquid-glass.png" alt="Esquina de Liquid Glass curvando lo que hay detrás del borde"><br><b>Liquid Glass</b><br>El borde curva lo que hay detrás. Algunos grabadores de pantalla no capturan este efecto.</td>
<td width="50%" valign="top"><img src="assets/readme/look-pill.png" alt="Esquina de la píldora flotando bajo el borde superior"><br><b>Estilo píldora</b><br>Flota bajo el borde superior con cuatro esquinas redondeadas, con o sin cristal. Orejas sigue siendo el estilo por defecto.</td>
</tr>
</table>

## Qué hace

La columna izquierda muestra el cristal activo y la derecha sin cristal. Todo funciona igual en ambos casos.

<table>
<tr><th>Con cristal (por defecto)</th><th>Sin cristal</th></tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/banners.gif" alt="Banners de un mensaje, dispositivos Bluetooth y Wi-Fi"><br><b>Banners</b><br>Muestra notificaciones de Windows, volumen, brillo, micrófono, Bloq Mayús/Num, batería, USB, Wi-Fi, Bluetooth y modo avión. Varios avisos se ponen en cola y salen uno tras otro.</td>
<td width="50%" valign="top"><img src="assets/readme/approve.gif" alt="Una solicitud de permiso respondida con un clic en Permitir"><br><b>Aprobar en el notch</b><br>Responde solicitudes de permiso de Claude, Codex y Antigravity con Permitir o Denegar. Requiere una <a href="#conectar-apps-ia-opcional">configuración única</a>.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/bubble.gif" alt="Una burbuja con minutos de enfoque, luego una gota de agua y una figura caminando"><br><b>Burbuja</b><br>Se separa junto al notch para mostrar minutos de Enfoque, recordatorios de agua o avisos para levantarte. Haz clic para abrir esa página al instante.</td>
<td width="50%" valign="top"><img src="assets/readme/live-tasks.gif" alt="Una descarga llena un anillo en la burbuja y luego un banner anuncia que terminó"><br><b>Tareas en vivo</b><br>Sigue copias de archivos, descargas y compilaciones. Viene apagado por defecto; mira <a href="#tareas-en-vivo">cómo activarlo</a>.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="assets/readme/localsend.gif" alt="Una imagen se suelta sobre el notch y se envía a un teléfono"><br><b>LocalSend</b><br>Suelta un archivo en el notch y elige un teléfono o PC en el mismo Wi-Fi para enviarlo. Funciona con <a href="https://localsend.org">LocalSend</a>.</td>
<td width="50%" valign="top"><img src="assets/readme/robot.gif" alt="El robot mira alrededor, inclina la cabeza y luego sonríe"><br><b>Robot</b><br>Tras 30 segundos inactivo sin música, un robot reemplaza al reloj. Se ve feliz con batería llena y triste cuando queda poca carga.</td>
</tr>
</table>

Otros detalles:

- El notch se encoge si tapa texto debajo y se oculta solo en juegos o videos a pantalla completa.
- Haz clic en el icono de la bandeja para abrir Ajustes, o clic derecho para Ajustes, Acerca de y Salir. Los cambios se aplican al momento y se guardan solos.
- La interfaz está disponible en vietnamita, inglés, chino simplificado, japonés, coreano, tailandés, español, portugués, alemán, ruso y francés. Elige en Ajustes > Sistema > Idioma. El instalador trae los mismos once idiomas en la esquina superior derecha. Las imágenes de esta página muestran la interfaz en inglés.
- Activar Iniciar con Windows pide permiso de administrador una sola vez.

## Diez páginas

Cambia de página con ‹ ›, o pasa el cursor por los puntos para elegir un icono. Las páginas que ocultes en Ajustes dejan de ejecutarse por completo.

<p align="center"><img src="assets/readme/pages.png" width="100%" alt="Las diez páginas, cinco con cristal y cinco sin cristal: Música, Notas, Tareas, Enfoque, Notificaciones, Salud, Clima, Calendario, Límites, LocalSend"></p>

| Página | Qué hace |
|---|---|
| Música | Portada, letra sincronizada, controles y barra de progreso para multimedia de Windows, iTunes y foobar2000. El fondo se adapta a los colores de la portada. |
| Notas | Notas y citas en una sola lista (por ejemplo, "Llamar 20:00" o "Dentista 28/10 14:30"). Las vencidas pasan a rojo; pulsa ⚙ para ajustar el aviso. |
| Tareas | Tareas semanales, mensuales o trimestrales con una franja semanal. Al llegar la hora sale una tarjeta central para marcarla Hecha o Posponer. |
| Enfoque | Ciclo Pomodoro (4 rondas de 25 minutos con descansos) en una tira. Mientras corre el reloj, la burbuja muestra los minutos que faltan. |
| Notificaciones | Lista unas 30 notificaciones recientes de Windows; haz clic para abrir su app. "Borrar todo" solo las oculta dentro del notch. |
| Salud | Recordatorios de agua y de levantarte aparecen en la burbuja. Pulsa el botón redondo para registrarlos o abre ⚙ para cambiar el intervalo. |
| Clima | Escribe una ciudad una vez para ver temperatura, curva de 5 franjas, humedad, viento (°C \| °F) y recorrido del sol o la luna. |
| Calendario | Cuadrícula mensual que empieza en lunes, con selector Solar \| Lunar en regiones que usan calendario lunar. |
| Límites | Muestra límites de 5 horas y semanales de Claude, Codex y Antigravity (solo apps instaladas) y avisa al 80% y 95%. |
| LocalSend | Envía y recibe fotos, archivos o texto con dispositivos en el mismo Wi-Fi vía [LocalSend](https://localsend.org). La recepción queda apagada hasta que abres esta página. |

La página Límites solo lee datos locales en tu PC y no envía nada por la red.

## Memoria y CPU

| Estado | RAM | CPU |
|---|---|---|
| Notch en reposo | 7,3 MB | 0% |
| Música sonando, píldora cerrada | 14,5 MB | 0,4% |
| Página de música abierta con aurora | 21,6 MB | 0,5% |

Medido en el Administrador de tareas en un equipo; las cifras reales varían según el PC.

<details>
<summary>Capturas del Administrador de tareas</summary>

![En reposo](assets/screenshots/task-manager.png)<br>
![Música sonando](assets/screenshots/task-manager-music-pill.png)<br>
![Página de música abierta](assets/screenshots/task-manager-music-page.png)

</details>

## Tareas en vivo

Actívalo en Ajustes > Funciones > Actividades en vivo (apagado por defecto). Mientras corre una tarea, la burbuja muestra un anillo de progreso y avisa al terminar:

- Explorador: sigue copias, movimientos, borrados y extracciones con porcentaje.
- Descargas: vigila la carpeta Descargas de Windows junto con Edge, Chrome y Brave. Haz clic en el aviso final para abrir la carpeta.
- Compilaciones: sigue compilaciones en la terminal y avisa si salieron bien o fallaron.

## Conectar apps IA (opcional)

Abre Ajustes > Funciones > Conectar apps IA y activa el interruptor de Claude Code / Desktop, Codex o Antigravity.

- El notch guarda una copia de tu configuración antes de añadir el enlace, y al apagarlo solo quita lo que agregó.
- En Codex, ábrelo tras activar el interruptor y ejecuta `/hooks` una vez para confiar en él.
- Los límites de uso de las tres apps se leen solos, sin configurar nada.
- Los avisos de aprobación muestran un resumen sencillo de lo que pide la app (ejecutar un comando, editar o leer archivos, abrir la web o llamar una herramienta). Si no respondes a tiempo o cierras el notch, la app pregunta en su propia ventana.

<details>
<summary>Configuración manual (avanzado)</summary>

Copia `puw-notch-approve.ps1` (y `puw-notch-statusline.ps1` para Claude Code en terminal) desde `tools/` a `~/.claude/`, y actualiza el archivo de configuración correspondiente (reemplaza `<name>` por tu usuario de Windows):

- Claude (`~/.claude/settings.json`):
```json
"statusLine": { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-statusline.ps1" },
"hooks": {
  "PermissionRequest": [
    { "matcher": "*", "hooks": [ { "type": "command", "command": "powershell -NoProfile -ExecutionPolicy Bypass -File C:/Users/<name>/.claude/puw-notch-approve.ps1", "timeout": 60 } ] }
  ]
}
```
- Codex (`~/.codex/hooks.json`): añade `-App Codex`.
- Antigravity (`~/.gemini/config/hooks.json`): añade `PreToolUse` con `matcher: "run_command"` y `-App Antigravity`.

</details>

## Compilar

```bash
cargo build --release
target/release/puw_notch.exe

# Generar el instalador en dist/
powershell -ExecutionPolicy Bypass -File tools/build-dist.ps1
# -> dist/puw-notch-setup-v<ver>-x64.exe
```

Ejecuta las pruebas con `cargo test`. Los ajustes se guardan en `%APPDATA%\PuwNotch\`, junto con `notch.log`.

Las notificaciones salen del centro de notificaciones de Windows, así que debes mantenerlas activadas. Si no quieres avisos en la esquina, activa No molestar en Configuración > Sistema > Notificaciones; el notch las seguirá mostrando.

## Créditos

Los datos del clima provienen de [Open-Meteo](https://open-meteo.com) (CC BY 4.0) y [wttr.in](https://wttr.in). Los iconos de clima y batería son de [Lucide](https://lucide.dev) (ISC), y los de banners son de [Tabler Icons](https://tabler.io/icons) (MIT). PUW Notch se publica bajo la [Licencia MIT](LICENSE).

Las imágenes de esta página están renderizadas con el diseño real de la app y datos de ejemplo.

## Colaboradores

Gracias a todos los que ayudan a mejorar PUW Notch.

<a href="https://github.com/erikpuw/puw_notch/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=erikpuw/puw_notch" alt="Colaboradores" />
</a>

## Apoyo

Si PUW Notch te resulta útil, puedes invitarme un café en [paypal.me/erikpuw](https://paypal.me/erikpuw).
