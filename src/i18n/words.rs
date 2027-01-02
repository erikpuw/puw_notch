use super::Lang;

const CLEAR_SKY: &str = "Clear sky";

fn key(vi: &str, en: &'static str) -> &'static str {
    if (vi, en) == ("Trời quang", "Clear") { CLEAR_SKY } else { en }
}

pub fn find(vi: &str, en: &'static str, lang: Lang) -> Option<&'static str> {
    let column = match lang {
        Lang::Vi | Lang::En => return None,
        Lang::Zh => 0,
        Lang::Ja => 1,
        Lang::Ko => 2,
        Lang::Th => 3,
        Lang::Es => 4,
        Lang::Pt => 5,
        Lang::De => 6,
        Lang::Ru => 7,
        Lang::Fr => 8,
    };
    let row = WORDS.binary_search_by_key(&key(vi, en), |w| w.0).ok()?;
    Some(WORDS[row].1[column])
}

#[rustfmt::skip]
const WORDS: &[(&str, [&str; 9])] = &[
    ("+{0} more · Pick device", ["还有 {0} 项 · 选择设备", "他 {0} 件 · 端末を選択", "외 {0}개 · 기기 선택", "อีก {0} รายการ · เลือกอุปกรณ์", "+{0} más · Elegir dispositivo", "+{0} mais · Escolher dispositivo", "+{0} mehr · Gerät wählen", "+{0} ещё · Выбрать устройство", "+{0} de plus · Choisir un appareil"]),
    ("30 days", ["30 天", "30日", "30일", "30 วัน", "30 días", "30 dias", "30 Tage", "30 дн.", "30 jours"]),
    ("4 rounds done", ["4 轮已完成", "4ラウンド完了", "4라운드 완료", "ครบ 4 รอบแล้ว", "4 rondas listas", "4 rodadas feitas", "4 Runden fertig", "4 раунда готово", "4 cycles terminés"]),
    ("5 h", ["5 小时", "5時間", "5시간", "5 ชม.", "5 h", "5 h", "5 Std.", "5 ч", "5 h"]),
    ("A Dynamic Island-style notch for Windows: clock, battery, music, tasks, notifications, health and status banners. Written in Rust and Direct2D, no WebView.", ["Windows 上的动态岛风格刘海：时间、电量、音乐、任务、通知、健康和状态横幅。使用 Rust 和 Direct2D 编写，不含 WebView。", "Windows向けのDynamic Island風ノッチ。時計、バッテリー、音楽、タスク、通知、健康、状態バナーを表示します。RustとDirect2Dで作られ、WebViewは使っていません。", "Windows용 다이내믹 아일랜드 스타일 노치입니다. 시계, 배터리, 음악, 할 일, 알림, 건강, 상태 배너를 보여 줍니다. Rust와 Direct2D로 만들었고 WebView를 쓰지 않습니다.", "น็อตช์สไตล์ Dynamic Island สำหรับ Windows: นาฬิกา แบตเตอรี่ เพลง งาน การแจ้งเตือน สุขภาพ และแบนเนอร์สถานะ เขียนด้วย Rust และ Direct2D ไม่ใช้ WebView", "Un notch estilo Dynamic Island para Windows: reloj, batería, música, tareas, notificaciones, salud y avisos de estado. Hecho en Rust y Direct2D, sin WebView.", "Um notch estilo Dynamic Island para Windows: relógio, bateria, música, tarefas, notificações, saúde e avisos de status. Feito em Rust e Direct2D, sem WebView.", "Eine Notch im Dynamic-Island-Stil für Windows: Uhr, Akku, Musik, Aufgaben, Meldungen, Gesundheit und Statusbanner. Geschrieben in Rust und Direct2D, ohne WebView.", "Вырез в стиле Dynamic Island для Windows: часы, батарея, музыка, задачи, уведомления, здоровье и баннеры состояния. Написано на Rust и Direct2D, без WebView.", "Un notch façon Dynamic Island pour Windows : horloge, batterie, musique, tâches, notifications, santé et bannières d'état. Écrit en Rust et Direct2D, sans WebView."]),
    ("A notch with the time, battery, music and alert banners", ["显示时间、电量、音乐和提醒横幅的刘海", "時刻、バッテリー、音楽、通知バナーを表示するノッチ", "시간, 배터리, 음악, 알림 배너를 보여 주는 노치", "น็อตช์แสดงเวลา แบตเตอรี่ เพลง และแบนเนอร์แจ้งเตือน", "Un notch con hora, batería, música y avisos", "Um notch com hora, bateria, música e avisos", "Eine Notch mit Uhr, Akku, Musik und Bannern", "Вырез с часами, батареей, музыкой и баннерами", "Un notch avec heure, batterie, musique et bannières"]),
    ("A robot shows on the pill when nothing is going on", ["空闲时胶囊上会出现机器人", "何もないときカプセルにロボットを表示", "아무 일도 없을 때 알약에 로봇 표시", "แสดงหุ่นยนต์บนแคปซูลเมื่อไม่มีอะไรทำงาน", "Un robot aparece en la píldora cuando no pasa nada", "Um robô aparece na pílula quando não há nada ativo", "Ein Roboter erscheint auf der Pille im Leerlauf", "Робот на пилюле, когда ничего не происходит", "Un robot s'affiche sur la pilule au repos"]),
    ("About", ["关于", "情報", "정보", "เกี่ยวกับ", "Acerca de", "Sobre", "Über", "О программе", "À propos"]),
    ("About PUW Notch", ["关于 PUW Notch", "PUW Notchについて", "PUW Notch 정보", "เกี่ยวกับ PUW Notch", "Acerca de PUW Notch", "Sobre o PUW Notch", "Über PUW Notch", "О PUW Notch", "À propos de PUW Notch"]),
    ("Accept", ["接收", "受信", "받기", "รับ", "Aceptar", "Aceitar", "Annehmen", "Принять", "Accepter"]),
    ("Access", ["访问", "アクセス", "접속", "เข้าถึง", "Acceso", "Acesso", "Zugriff", "Доступ", "Accès"]),
    ("Add a note… (e.g. Call 20:00)", ["添加备忘…（如：开会 20:00）", "メモを追加…（例: 会議 20:00）", "메모 추가… (예: 회의 20:00)", "เพิ่มโน้ต… (เช่น ประชุม 20:00)", "Añadir nota… (ej. Llamar 20:00)", "Adicionar nota… (ex. Ligar 20:00)", "Notiz hinzufügen… (z. B. Anruf 20:00)", "Добавить заметку… (напр. Звонок 20:00)", "Ajouter une note… (ex. Appel 20:00)"]),
    ("Add a task…", ["添加任务…", "タスクを追加…", "할 일 추가…", "เพิ่มงาน…", "Añadir tarea…", "Adicionar tarefa…", "Aufgabe hinzufügen…", "Добавить задачу…", "Ajouter une tâche…"]),
    ("Adds a hook to ~/.claude/settings.json", ["在 ~/.claude/settings.json 中添加 hook", "~/.claude/settings.json に hook を追加", "~/.claude/settings.json에 hook 추가", "เพิ่ม hook ใน ~/.claude/settings.json", "Añade un hook en ~/.claude/settings.json", "Adiciona um hook em ~/.claude/settings.json", "Fügt einen Hook in ~/.claude/settings.json ein", "Добавляет хук в ~/.claude/settings.json", "Ajoute un hook dans ~/.claude/settings.json"]),
    ("Adds a hook to ~/.gemini/config/hooks.json", ["在 ~/.gemini/config/hooks.json 中添加 hook", "~/.gemini/config/hooks.json に hook を追加", "~/.gemini/config/hooks.json에 hook 추가", "เพิ่ม hook ใน ~/.gemini/config/hooks.json", "Añade un hook en ~/.gemini/config/hooks.json", "Adiciona um hook em ~/.gemini/config/hooks.json", "Fügt einen Hook in ~/.gemini/config/hooks.json ein", "Добавляет хук в ~/.gemini/config/hooks.json", "Ajoute un hook dans ~/.gemini/config/hooks.json"]),
    ("After turning on, type /hooks in Codex to trust it", ["开启后，在 Codex 中输入 /hooks 以信任", "オンにした後、Codexで /hooks と入力して信頼", "켠 뒤 Codex에서 /hooks를 입력해 신뢰 설정", "เปิดแล้วพิมพ์ /hooks ใน Codex เพื่อเชื่อถือ", "Tras activarlo, escribe /hooks en Codex para confiar", "Após ativar, digite /hooks no Codex para confiar", "Nach dem Aktivieren /hooks in Codex zum Vertrauen eingeben", "После включения введите /hooks в Codex для доверия", "Après activation, tapez /hooks dans Codex pour approuver"]),
    ("Airplane mode", ["飞行模式", "機内モード", "비행기 모드", "โหมดเครื่องบิน", "Modo avión", "Modo avião", "Flugmodus", "Режим полёта", "Mode avion"]),
    ("Allow", ["允许", "許可", "허용", "อนุญาต", "Permitir", "Permitir", "Erlauben", "Разрешить", "Autoriser"]),
    ("Allow calling this MCP tool?", ["允许调用此 MCP 工具？", "このMCPツールの呼び出しを許可しますか？", "이 MCP 도구 호출을 허용할까요?", "อนุญาตให้เรียกเครื่องมือ MCP นี้ไหม?", "¿Permitir llamar a esta herramienta MCP?", "Permitir chamar esta ferramenta MCP?", "Aufruf dieses MCP-Tools erlauben?", "Разрешить вызов этого инструмента MCP?", "Autoriser l'appel de cet outil MCP ?"]),
    ("Allow calling {0} from {1}?", ["允许调用 {1} 的 {0}？", "{1} の {0} の呼び出しを許可しますか？", "{1}의 {0} 호출을 허용할까요?", "อนุญาตให้เรียก {0} จาก {1} ไหม?", "¿Permitir llamar a {0} desde {1}?", "Permitir chamar {0} de {1}?", "Aufruf von {0} aus {1} erlauben?", "Разрешить вызов {0} из {1}?", "Autoriser l'appel de {0} depuis {1} ?"]),
    ("Allow deleting external file?", ["允许删除项目外的文件？", "プロジェクト外のファイルの削除を許可しますか？", "프로젝트 외부 파일 삭제를 허용할까요?", "อนุญาตให้ลบไฟล์นอกโปรเจกต์ไหม?", "¿Permitir borrar un archivo externo?", "Permitir excluir arquivo externo?", "Externes Dateilöschen erlauben?", "Разрешить удаление внешнего файла?", "Autoriser la suppression d'un fichier externe ?"]),
    ("Allow deleting this file?", ["允许删除此文件？", "このファイルの削除を許可しますか？", "이 파일 삭제를 허용할까요?", "อนุญาตให้ลบไฟล์นี้ไหม?", "¿Permitir borrar este archivo?", "Permitir excluir este arquivo?", "Löschen dieser Datei erlauben?", "Разрешить удаление этого файла?", "Autoriser la suppression de ce fichier ?"]),
    ("Allow editing external file?", ["允许编辑项目外的文件？", "プロジェクト外のファイルの編集を許可しますか？", "프로젝트 외부 파일 편집을 허용할까요?", "อนุญาตให้แก้ไขไฟล์นอกโปรเจกต์ไหม?", "¿Permitir editar un archivo externo?", "Permitir editar arquivo externo?", "Bearbeiten einer externen Datei erlauben?", "Разрешить правку внешнего файла?", "Autoriser la modification d'un fichier externe ?"]),
    ("Allow editing this file?", ["允许编辑此文件？", "このファイルの編集を許可しますか？", "이 파일 편집을 허용할까요?", "อนุญาตให้แก้ไขไฟล์นี้ไหม?", "¿Permitir editar este archivo?", "Permitir editar este arquivo?", "Bearbeiten dieser Datei erlauben?", "Разрешить правку этого файла?", "Autoriser la modification de ce fichier ?"]),
    ("Allow granting this permission?", ["允许授予此权限？", "この権限の付与を許可しますか？", "이 권한 부여를 허용할까요?", "อนุญาตให้ให้สิทธิ์นี้ไหม?", "¿Permitir conceder este permiso?", "Permitir conceder esta permissão?", "Diese Berechtigung erteilen?", "Разрешить выдать это право?", "Autoriser l'octroi de cette permission ?"]),
    ("Allow moving this file?", ["允许移动此文件？", "このファイルの移動を許可しますか？", "이 파일 이동을 허용할까요?", "อนุญาตให้ย้ายไฟล์นี้ไหม?", "¿Permitir mover este archivo?", "Permitir mover este arquivo?", "Verschieben dieser Datei erlauben?", "Разрешить перемещение файла?", "Autoriser le déplacement de ce fichier ?"]),
    ("Allow reading external file?", ["允许读取项目外的文件？", "プロジェクト外のファイルの読み取りを許可しますか？", "프로젝트 외부 파일 읽기를 허용할까요?", "อนุญาตให้อ่านไฟล์นอกโปรเจกต์ไหม?", "¿Permitir leer un archivo externo?", "Permitir ler arquivo externo?", "Lesen einer externen Datei erlauben?", "Разрешить чтение внешнего файла?", "Autoriser la lecture d'un fichier externe ?"]),
    ("Allow reading this file?", ["允许读取此文件？", "このファイルの読み取りを許可しますか？", "이 파일 읽기를 허용할까요?", "อนุญาตให้อ่านไฟล์นี้ไหม?", "¿Permitir leer este archivo?", "Permitir ler este arquivo?", "Lesen dieser Datei erlauben?", "Разрешить чтение этого файла?", "Autoriser la lecture de ce fichier ?"]),
    ("Allow running this command?", ["允许运行此命令？", "このコマンドの実行を許可しますか？", "이 명령 실행을 허용할까요?", "อนุญาตให้รันคำสั่งนี้ไหม?", "¿Permitir ejecutar este comando?", "Permitir executar este comando?", "Diesen Befehl ausführen?", "Разрешить запуск этой команды?", "Autoriser l'exécution de cette commande ?"]),
    ("Allow running this task?", ["允许运行此任务？", "このタスクの実行を許可しますか？", "이 작업 실행을 허용할까요?", "อนุญาตให้รันงานนี้ไหม?", "¿Permitir ejecutar esta tarea?", "Permitir executar esta tarefa?", "Diese Aufgabe ausführen?", "Разрешить запуск этой задачи?", "Autoriser l'exécution de cette tâche ?"]),
    ("Allow running {0}?", ["允许运行 {0}？", "{0} の実行を許可しますか？", "{0} 실행을 허용할까요?", "อนุญาตให้รัน {0} ไหม?", "¿Permitir ejecutar {0}?", "Permitir executar {0}?", "{0} ausführen?", "Разрешить запуск {0}?", "Autoriser l'exécution de {0} ?"]),
    ("Allow this request?", ["允许此请求？", "このリクエストを許可しますか？", "이 요청을 허용할까요?", "อนุญาตคำขอนี้ไหม?", "¿Permitir esta solicitud?", "Permitir esta solicitação?", "Diese Anfrage erlauben?", "Разрешить этот запрос?", "Autoriser cette requête ?"]),
    ("Allow web access?", ["允许访问网络？", "Webアクセスを許可しますか？", "웹 접속을 허용할까요?", "อนุญาตให้เข้าถึงเว็บไหม?", "¿Permitir acceso web?", "Permitir acesso à web?", "Webzugriff erlauben?", "Разрешить доступ в сеть?", "Autoriser l'accès web ?"]),
    ("Allow writing external file?", ["允许写入项目外的文件？", "プロジェクト外のファイルへの書き込みを許可しますか？", "프로젝트 외부 파일 쓰기를 허용할까요?", "อนุญาตให้เขียนไฟล์นอกโปรเจกต์ไหม?", "¿Permitir escribir en un archivo externo?", "Permitir gravar arquivo externo?", "Schreiben in externe Datei erlauben?", "Разрешить запись во внешний файл?", "Autoriser l'écriture d'un fichier externe ?"]),
    ("Allow writing this file?", ["允许写入此文件？", "このファイルへの書き込みを許可しますか？", "이 파일 쓰기를 허용할까요?", "อนุญาตให้เขียนไฟล์นี้ไหม?", "¿Permitir escribir este archivo?", "Permitir gravar este arquivo?", "Schreiben dieser Datei erlauben?", "Разрешить запись в этот файл?", "Autoriser l'écriture de ce fichier ?"]),
    ("Answer Claude, Codex and Antigravity requests on the banner", ["在横幅上回应 Claude、Codex 和 Antigravity 的请求", "Claude、Codex、Antigravityの確認にバナーで回答", "배너에서 Claude, Codex, Antigravity 요청에 응답", "ตอบคำขอจาก Claude, Codex และ Antigravity บนแบนเนอร์", "Responde solicitudes de Claude, Codex y Antigravity en el banner", "Responda pedidos do Claude, Codex e Antigravity no banner", "Anfragen von Claude, Codex und Antigravity im Banner beantworten", "Отвечайте на запросы Claude, Codex и Antigravity на баннере", "Répondez à Claude, Codex et Antigravity sur la bannière"]),
    ("Antigravity: approvals", ["Antigravity：审批", "Antigravity: 承認", "Antigravity: 승인", "Antigravity: การอนุมัติ", "Antigravity: aprobaciones", "Antigravity: aprovações", "Antigravity: Freigaben", "Antigravity: одобрения", "Antigravity : approbations"]),
    ("Applies to the whole interface right away", ["立即应用到整个界面", "画面全体にすぐ反映されます", "전체 화면에 바로 적용됩니다", "ใช้กับทั้งหน้าจอทันที", "Se aplica a toda la interfaz al instante", "Aplica-se a toda a interface na hora", "Gilt sofort für die gesamte Oberfläche", "Сразу применяется ко всему интерфейсу", "S'applique tout de suite à toute l'interface"]),
    ("Approve AI task", ["批准 AI 任务", "AIタスクの承認", "AI 작업 승인", "อนุมัติงาน AI", "Aprobar tarea IA", "Aprovar tarefa IA", "KI-Aufgabe freigeben", "Одобрить задачу ИИ", "Approuver la tâche IA"]),
    ("Approve Claude Code, Codex and Antigravity right on the notch", ["直接在刘海上批准 Claude Code、Codex 和 Antigravity", "Claude Code、Codex、Antigravityをノッチ上で承認", "노치에서 바로 Claude Code, Codex, Antigravity 승인", "อนุมัติ Claude Code, Codex และ Antigravity บนน็อตช์", "Aprueba Claude Code, Codex y Antigravity en el notch", "Aprove Claude Code, Codex e Antigravity no notch", "Claude Code, Codex und Antigravity direkt in der Notch freigeben", "Одобряйте Claude Code, Codex и Antigravity прямо в вырезе", "Approuvez Claude Code, Codex et Antigravity sur le notch"]),
    ("Approve MCP tool", ["批准 MCP 工具", "MCPツールの承認", "MCP 도구 승인", "อนุมัติเครื่องมือ MCP", "Aprobar herramienta MCP", "Aprovar ferramenta MCP", "MCP-Tool freigeben", "Одобрить инструмент MCP", "Approuver l'outil MCP"]),
    ("Approve command", ["批准命令", "コマンドの承認", "명령 승인", "อนุมัติคำสั่ง", "Aprobar comando", "Aprovar comando", "Befehl freigeben", "Одобрить команду", "Approuver la commande"]),
    ("Approve external file delete", ["批准删除项目外文件", "外部ファイル削除の承認", "외부 파일 삭제 승인", "อนุมัติลบไฟล์นอกโปรเจกต์", "Aprobar borrado externo", "Aprovar exclusão externa", "Externes Löschen freigeben", "Одобрить внешнее удаление", "Approuver suppression externe"]),
    ("Approve external file edit", ["批准编辑项目外文件", "外部ファイル編集の承認", "외부 파일 편집 승인", "อนุมัติแก้ไขไฟล์นอกโปรเจกต์", "Aprobar edición externa", "Aprovar edição externa", "Externe Bearbeitung freigeben", "Одобрить внешнюю правку", "Approuver édition externe"]),
    ("Approve external file move", ["批准移动项目外文件", "外部ファイル移動の承認", "외부 파일 이동 승인", "อนุมัติย้ายไฟล์นอกโปรเจกต์", "Aprobar movimiento externo", "Aprovar movimento externo", "Externes Verschieben freigeben", "Одобрить внешний перенос", "Approuver déplacement externe"]),
    ("Approve external file read", ["批准读取项目外文件", "外部ファイル読み取りの承認", "외부 파일 읽기 승인", "อนุมัติอ่านไฟล์นอกโปรเจกต์", "Aprobar lectura externa", "Aprovar leitura externa", "Externes Lesen freigeben", "Одобрить внешнее чтение", "Approuver lecture externe"]),
    ("Approve external file write", ["批准写入项目外文件", "外部ファイル書き込みの承認", "외부 파일 쓰기 승인", "อนุมัติเขียนไฟล์นอกโปรเจกต์", "Aprobar escritura externa", "Aprovar escrita externa", "Externes Schreiben freigeben", "Одобрить внешнюю запись", "Approuver écriture externe"]),
    ("Approve file delete", ["批准删除文件", "ファイル削除の承認", "파일 삭제 승인", "อนุมัติลบไฟล์", "Aprobar borrado", "Aprovar exclusão", "Dateilöschen freigeben", "Одобрить удаление файла", "Approuver la suppression"]),
    ("Approve file edit", ["批准编辑文件", "ファイル編集の承認", "파일 편집 승인", "อนุมัติแก้ไขไฟล์", "Aprobar edición", "Aprovar edição", "Bearbeitung freigeben", "Одобрить правку файла", "Approuver l'édition"]),
    ("Approve file move", ["批准移动文件", "ファイル移動の承認", "파일 이동 승인", "อนุมัติย้ายไฟล์", "Aprobar movimiento", "Aprovar movimento", "Verschieben freigeben", "Одобрить перенос файла", "Approuver le déplacement"]),
    ("Approve file read", ["批准读取文件", "ファイル読み取りの承認", "파일 읽기 승인", "อนุมัติอ่านไฟล์", "Aprobar lectura", "Aprovar leitura", "Lesen freigeben", "Одобрить чтение файла", "Approuver la lecture"]),
    ("Approve file write", ["批准写入文件", "ファイル書き込みの承認", "파일 쓰기 승인", "อนุมัติเขียนไฟล์", "Aprobar escritura", "Aprovar escrita", "Schreiben freigeben", "Одобрить запись файла", "Approuver l'écriture"]),
    ("Approve on the notch", ["在刘海上审批", "ノッチ上で承認", "노치에서 승인", "อนุมัติบนน็อตช์", "Aprobar en el notch", "Aprovar no notch", "In der Notch freigeben", "Одобрение в вырезе", "Approuver sur le notch"]),
    ("Approve permission", ["批准权限", "権限の承認", "권한 승인", "อนุมัติสิทธิ์", "Aprobar permiso", "Aprovar permissão", "Berechtigung freigeben", "Одобрить разрешение", "Approuver la permission"]),
    ("Approve request", ["批准请求", "リクエストの承認", "요청 승인", "อนุมัติคำขอ", "Aprobar solicitud", "Aprovar pedido", "Anfrage freigeben", "Одобрить запрос", "Approuver la requête"]),
    ("Approve unsandboxed run", ["批准在沙盒外运行", "サンドボックス外の実行を承認", "샌드박스 외부 실행 승인", "อนุมัติรันนอกแซนด์บ็อกซ์", "Aprobar sin sandbox", "Aprovar sem sandbox", "Ohne Sandbox ausführen", "Одобрить запуск вне песочницы", "Approuver hors sandbox"]),
    ("Approve web access", ["批准访问网络", "Webアクセスの承認", "웹 접속 승인", "อนุมัติเข้าถึงเว็บ", "Aprobar acceso web", "Aprovar acesso web", "Webzugriff freigeben", "Одобрить доступ в сеть", "Approuver l'accès web"]),
    ("Approve {0}", ["批准 {0}", "{0} の承認", "{0} 승인", "อนุมัติ {0}", "Aprobar {0}", "Aprovar {0}", "{0} freigeben", "Одобрить {0}", "Approuver {0}"]),
    ("Away ≥ 5 min: starts over", ["离开 ≥ 5 分钟：重新计时", "5分以上離席で計測し直し", "5분 이상 자리 비움: 다시 시작", "ห่างเครื่อง ≥ 5 นาที: เริ่มใหม่", "Ausente ≥ 5 min: reinicia", "Ausente ≥ 5 min: reinicia", "Abwesend ≥ 5 Min.: neu", "Нет ≥ 5 мин: сброс", "Absent ≥ 5 min : repart"]),
    ("Banners for copies, downloads and builds in progress", ["复制、下载和构建进行中的横幅", "コピー、ダウンロード、ビルド中のバナー", "복사, 다운로드, 빌드 진행 배너", "แบนเนอร์สำหรับการคัดลอก ดาวน์โหลด และบิลด์", "Banners para copias, descargas y compilaciones", "Banners para cópias, downloads e builds", "Banner für Kopien, Downloads und Builds", "Баннеры копирования, загрузок и сборок", "Bannières pour copies, téléchargements et builds"]),
    ("Battery", ["电池", "バッテリー", "배터리", "แบตเตอรี่", "Batería", "Bateria", "Akku", "Батарея", "Batterie"]),
    ("Battery critical", ["电量极低", "バッテリー残量わずか", "배터리 매우 부족", "แบตเตอรี่ใกล้หมด", "Batería crítica", "Bateria crítica", "Akku kritisch", "Батарея почти разряжена", "Batterie critique"]),
    ("Battery saver", ["省电模式", "バッテリー節約機能", "배터리 절약 모드", "โหมดประหยัดแบตเตอรี่", "Ahorro de batería", "Economia de bateria", "Stromsparmodus", "Экономия заряда", "Économiseur de batterie"]),
    ("Bluetooth off", ["蓝牙已关闭", "Bluetooth オフ", "Bluetooth 꺼짐", "ปิด Bluetooth", "Bluetooth desactivado", "Bluetooth desligado", "Bluetooth aus", "Bluetooth выкл.", "Bluetooth désactivé"]),
    ("Bluetooth on", ["蓝牙已开启", "Bluetooth オン", "Bluetooth 켜짐", "เปิด Bluetooth", "Bluetooth activado", "Bluetooth ligado", "Bluetooth an", "Bluetooth вкл.", "Bluetooth activé"]),
    ("Break is over", ["休息结束", "休憩終了", "휴식 끝", "หมดเวลาพัก", "Fin del descanso", "Fim da pausa", "Pause vorbei", "Перерыв окончен", "Fin de la pause"]),
    ("Brightness", ["亮度", "明るさ", "밝기", "ความสว่าง", "Brillo", "Brilho", "Helligkeit", "Яркость", "Luminosité"]),
    ("Build", ["构建", "ビルド", "빌드", "บิลด์", "Compilar", "Compilar", "Build", "Сборка", "Compiler"]),
    ("Build Rust", ["构建 Rust", "Rustをビルド", "Rust 빌드", "บิลด์ Rust", "Compilar Rust", "Compilar Rust", "Rust bauen", "Сборка Rust", "Compiler Rust"]),
    ("Calendar", ["日历", "カレンダー", "캘린더", "ปฏิทิน", "Calendario", "Calendário", "Kalender", "Календарь", "Calendrier"]),
    ("Call tool", ["调用工具", "ツール呼び出し", "도구 호출", "เรียกเครื่องมือ", "Llamar herramienta", "Chamar ferramenta", "Tool aufrufen", "Вызов инструмента", "Appeler un outil"]),
    ("Call {0} ({1}): {2}", ["调用 {0}（{1}）：{2}", "{0} を呼び出し ({1}): {2}", "{0} 호출 ({1}): {2}", "เรียก {0} ({1}): {2}", "Llamar {0} ({1}): {2}", "Chamar {0} ({1}): {2}", "{0} aufrufen ({1}): {2}", "Вызов {0} ({1}): {2}", "Appeler {0} ({1}) : {2}"]),
    ("Cancel", ["取消", "キャンセル", "취소", "ยกเลิก", "Cancelar", "Cancelar", "Abbrechen", "Отмена", "Annuler"]),
    ("Cancelled", ["已取消", "キャンセルしました", "취소됨", "ยกเลิกแล้ว", "Cancelado", "Cancelado", "Abgebrochen", "Отменено", "Annulé"]),
    ("Cannot open file", ["无法打开文件", "ファイルを開けません", "파일을 열 수 없음", "เปิดไฟล์ไม่ได้", "No se pudo abrir el archivo", "Não foi possível abrir", "Datei nicht öffenbar", "Не удалось открыть файл", "Impossible d'ouvrir le fichier"]),
    ("Charger connected", ["已接通电源", "充電器を接続しました", "충전기 연결됨", "เสียบที่ชาร์จแล้ว", "Cargador conectado", "Carregador conectado", "Ladegerät verbunden", "Зарядка подключена", "Chargeur branché"]),
    ("Charging", ["正在充电", "充電中", "충전 중", "กำลังชาร์จ", "Cargando", "Carregando", "Lädt", "Заряжается", "En charge"]),
    ("Check Rust", ["检查 Rust", "Rustをチェック", "Rust 검사", "ตรวจ Rust", "Comprobar Rust", "Verificar Rust", "Rust prüfen", "Проверка Rust", "Vérifier Rust"]),
    ("Claude Code / Desktop: approvals", ["Claude Code / Desktop：审批", "Claude Code / Desktop: 承認", "Claude Code / Desktop: 승인", "Claude Code / Desktop: การอนุมัติ", "Claude Code / Desktop: aprobaciones", "Claude Code / Desktop: aprovações", "Claude Code / Desktop: Freigaben", "Claude Code / Desktop: одобрения", "Claude Code / Desktop : approbations"]),
    ("Clear", ["清除", "クリア", "지우기", "ล้าง", "Limpiar", "Limpar", "Leeren", "Очистить", "Effacer"]),
    ("Clear all", ["全部清除", "すべて消去", "모두 지우기", "ล้างทั้งหมด", "Borrar todo", "Limpar tudo", "Alle löschen", "Очистить всё", "Tout effacer"]),
    ("Clear sky", ["晴", "快晴", "맑음", "ท้องฟ้าแจ่มใส", "Despejado", "Céu limpo", "Klar", "Ясно", "Ciel dégagé"]),
    ("Click to seek", ["点击跳转", "クリックで移動", "클릭하여 이동", "คลิกเพื่อเลื่อน", "Clic para buscar", "Clique para ir", "Klicken zum Spulen", "Клик для перемотки", "Cliquer pour avancer"]),
    ("Clipboard text", ["剪贴板文本", "クリップボードのテキスト", "클립보드 텍스트", "ข้อความจากคลิปบอร์ด", "Texto del portapapeles", "Texto da área de transf.", "Zwischenablage-Text", "Текст из буфера", "Texte du presse-papiers"]),
    ("Cloudy", ["多云", "くもり", "흐림", "เมฆมาก", "Nublado", "Nublado", "Bewölkt", "Облачно", "Nuageux"]),
    ("Codex: approvals", ["Codex：审批", "Codex: 承認", "Codex: 승인", "Codex: การอนุมัติ", "Codex: aprobaciones", "Codex: aprovações", "Codex: Freigaben", "Codex: одобрения", "Codex : approbations"]),
    ("Color mode", ["颜色模式", "カラーモード", "색상 모드", "โหมดสี", "Modo de color", "Modo de cor", "Farbmodus", "Цветовой режим", "Mode couleur"]),
    ("Connect AI apps", ["连接 AI 应用", "AIアプリとの接続", "AI 앱 연결", "เชื่อมต่อแอป AI", "Conectar apps IA", "Conectar apps IA", "KI-Apps verbinden", "Подключить ИИ-приложения", "Connecter des apps IA"]),
    ("Connected", ["已连接", "接続しました", "연결됨", "เชื่อมต่อแล้ว", "Conectado", "Conectado", "Verbunden", "Подключено", "Connecté"]),
    ("Connected to {0}", ["已连接 {0}", "{0} に接続しました", "{0}에 연결됨", "เชื่อมต่อ {0} แล้ว", "Conectado a {0}", "Conectado a {0}", "Verbunden mit {0}", "Подключено к {0}", "Connecté à {0}"]),
    ("Connection failed", ["连接失败", "接続できません", "연결 실패", "เชื่อมต่อไม่สำเร็จ", "Falló la conexión", "Falha na conexão", "Verbindung fehlgeschlagen", "Ошибка подключения", "Échec de connexion"]),
    ("Connection lost", ["连接中断", "接続が切れました", "연결 끊김", "การเชื่อมต่อขาดหาย", "Conexión perdida", "Conexão perdida", "Verbindung verloren", "Соединение потеряно", "Connexion perdue"]),
    ("Copied text from {0}", ["已复制来自 {0} 的文本", "{0} のテキストをコピーしました", "{0}에서 보낸 텍스트 복사됨", "คัดลอกข้อความจาก {0} แล้ว", "Texto copiado de {0}", "Texto copiado de {0}", "Text von {0} kopiert", "Текст от {0} скопирован", "Texte copié depuis {0}"]),
    ("Copy", ["复制", "コピー", "복사", "คัดลอก", "Copiar", "Copiar", "Kopieren", "Копировать", "Copier"]),
    ("Copying files", ["正在复制文件", "ファイルをコピー中", "파일 복사 중", "กำลังคัดลอกไฟล์", "Copiando archivos", "Copiando arquivos", "Dateien kopieren", "Копирование файлов", "Copie de fichiers"]),
    ("Could not back up", ["无法备份", "バックアップできません", "백업할 수 없음", "สำรองข้อมูลไม่ได้", "No se pudo respaldar", "Falha no backup", "Sicherung fehlgeschlagen", "Не удалось сделать копию", "Échec de la sauvegarde"]),
    ("Could not connect", ["无法连接", "接続できませんでした", "연결할 수 없음", "เชื่อมต่อไม่ได้", "No se pudo conectar", "Falha ao conectar", "Verbindung nicht möglich", "Не удалось подключиться", "Connexion impossible"]),
    ("Could not create", ["无法创建", "作成できません", "만들 수 없음", "สร้างไม่ได้", "No se pudo crear", "Falha ao criar", "Erstellen fehlgeschlagen", "Не удалось создать", "Création impossible"]),
    ("Could not create the script folder", ["无法创建脚本文件夹", "スクリプトフォルダーを作成できません", "스크립트 폴더를 만들 수 없음", "สร้างโฟลเดอร์สคริปต์ไม่ได้", "No se pudo crear la carpeta del script", "Falha ao criar pasta do script", "Skriptordner nicht erstellbar", "Не удалось создать папку скрипта", "Impossible de créer le dossier du script"]),
    ("Could not replace", ["无法替换", "置き換えできません", "바꿀 수 없음", "แทนที่ไม่ได้", "No se pudo reemplazar", "Falha ao substituir", "Ersetzen fehlgeschlagen", "Не удалось заменить", "Remplacement impossible"]),
    ("Could not write", ["无法写入", "書き込めません", "쓸 수 없음", "เขียนไม่ได้", "No se pudo escribir", "Falha ao gravar", "Schreiben fehlgeschlagen", "Не удалось записать", "Écriture impossible"]),
    ("Could not write the script", ["无法写入脚本", "スクリプトを書き込めません", "스크립트를 쓸 수 없음", "เขียนสคริปต์ไม่ได้", "No se pudo escribir el script", "Falha ao gravar o script", "Skript nicht schreibbar", "Не удалось записать скрипт", "Impossible d'écrire le script"]),
    ("Create", ["创建", "作成", "만들기", "สร้าง", "Crear", "Criar", "Erstellen", "Создать", "Créer"]),
    ("Dark", ["深色", "ダーク", "어둡게", "มืด", "Oscuro", "Escuro", "Dunkel", "Тёмная", "Sombre"]),
    ("Dark veil", ["遮罩深度", "暗さ", "어두운 막", "ความเข้มของสีทับ", "Velo oscuro", "Véu escuro", "Dunkler Schleier", "Затемнение", "Voile sombre"]),
    ("Decline", ["拒绝", "拒否", "거부", "ปฏิเสธ", "Rechazar", "Recusar", "Ablehnen", "Отклонить", "Refuser"]),
    ("Declined", ["对方已拒绝", "拒否されました", "거부됨", "ถูกปฏิเสธ", "Rechazado", "Recusado", "Abgelehnt", "Отклонено", "Refusé"]),
    ("Delete", ["删除", "削除", "삭제", "ลบ", "Eliminar", "Excluir", "Löschen", "Удалить", "Supprimer"]),
    ("Delete file", ["删除文件", "ファイル削除", "파일 삭제", "ลบไฟล์", "Eliminar archivo", "Excluir arquivo", "Datei löschen", "Удалить файл", "Supprimer fichier"]),
    ("Delete outside project", ["删除项目外文件", "プロジェクト外の削除", "프로젝트 외부 삭제", "ลบนอกโปรเจกต์", "Eliminar fuera", "Excluir fora", "Extern löschen", "Удалить вне проекта", "Supprimer hors projet"]),
    ("Deleting files", ["正在删除文件", "ファイルを削除中", "파일 삭제 중", "กำลังลบไฟล์", "Eliminando archivos", "Excluindo arquivos", "Dateien löschen", "Удаление файлов", "Suppression de fichiers"]),
    ("Deny", ["拒绝", "拒否", "거부", "ไม่อนุญาต", "Denegar", "Negar", "Verweigern", "Запретить", "Refuser"]),
    ("Disconnected", ["已断开连接", "切断しました", "연결 해제됨", "ตัดการเชื่อมต่อแล้ว", "Desconectado", "Desconectado", "Getrennt", "Отключено", "Déconnecté"]),
    ("Display", ["显示器", "ディスプレイ", "디스플레이", "จอภาพ", "Pantalla", "Tela", "Bildschirm", "Дисплей", "Écran"]),
    ("Donate (PayPal)", ["捐助 (PayPal)", "寄付 (PayPal)", "후원 (PayPal)", "สนับสนุน (PayPal)", "Donar (PayPal)", "Doar (PayPal)", "Spenden (PayPal)", "Поддержать (PayPal)", "Faire un don (PayPal)"]),
    ("Done", ["完成", "完了", "완료", "เสร็จ", "Hecho", "Feito", "Fertig", "Готово", "Terminé"]),
    ("Done at {0}", ["{0} 完成", "{0} に終了", "{0}에 완료", "เสร็จเวลา {0}", "Hecho a las {0}", "Feito às {0}", "Fertig um {0}", "Готово в {0}", "Terminé à {0}"]),
    ("Download", ["下载", "ダウンロード", "다운로드", "ดาวน์โหลด", "Descarga", "Download", "Download", "Загрузка", "Téléchargement"]),
    ("Download complete", ["下载完成", "ダウンロード完了", "다운로드 완료", "ดาวน์โหลดเสร็จแล้ว", "Descarga completa", "Download concluído", "Download fertig", "Загрузка завершена", "Téléchargement terminé"]),
    ("Download stopped", ["下载已停止", "ダウンロード停止", "다운로드 중지됨", "หยุดดาวน์โหลดแล้ว", "Descarga detenida", "Download parado", "Download gestoppt", "Загрузка остановлена", "Téléchargement arrêté"]),
    ("Drop files here", ["将文件拖到此处", "ここにファイルをドロップ", "여기에 파일 놓기", "วางไฟล์ที่นี่", "Suelta archivos aquí", "Solte arquivos aqui", "Dateien hier ablegen", "Перетащите файлы сюда", "Déposez vos fichiers ici"]),
    ("Due", ["截止", "期限", "기한", "กำหนด", "Vence", "Prazo", "Fällig", "Срок", "Échéance"]),
    ("Due today", ["今天到期", "今日が期限", "오늘 마감", "ครบกำหนดวันนี้", "Vence hoy", "Vence hoje", "Heute fällig", "Срок сегодня", "Pour aujourd'hui"]),
    ("Ears", ["刘海", "ノッチ型", "노치형", "แบบติดขอบ", "Orejas", "Notch", "Notch", "Вырез", "Encoche"]),
    ("Edit file", ["编辑文件", "ファイル編集", "파일 편집", "แก้ไขไฟล์", "Editar archivo", "Editar arquivo", "Datei bearbeiten", "Править файл", "Modifier fichier"]),
    ("Edit outside project", ["编辑项目外文件", "プロジェクト外の編集", "프로젝트 외부 편집", "แก้ไขนอกโปรเจกต์", "Editar fuera", "Editar fora", "Extern bearbeiten", "Править вне проекта", "Modifier hors projet"]),
    ("Editing", ["编辑中", "編集中", "편집 중", "กำลังแก้ไข", "Editando", "Editando", "Bearbeite", "Правка", "Édition"]),
    ("Effects", ["效果", "効果", "효과", "เอฟเฟกต์", "Efectos", "Efeitos", "Effekte", "Эффекты", "Effets"]),
    ("Ended:", ["已结束：", "終了:", "종료됨:", "สิ้นสุดแล้ว:", "Finalizado:", "Encerrado:", "Beendet:", "Завершено:", "Terminé :"]),
    ("Esc: remind me later for all", ["Esc：全部稍后提醒", "Esc: すべて後で通知", "Esc: 모두 나중에 알림", "Esc: เตือนทั้งหมดภายหลัง", "Esc: posponer todos", "Esc: adiar todos", "Esc: alle später erinnern", "Esc: отложить всё", "Échap : tout reporter"]),
    ("Every", ["间隔", "間隔", "간격", "ทุกๆ", "Cada", "A cada", "Alle", "Каждые", "Chaque"]),
    ("Extracting files", ["正在解压文件", "ファイルを展開中", "파일 압축 푸는 중", "กำลังแตกไฟล์", "Extrayendo archivos", "Extraindo arquivos", "Entpacke Dateien", "Распаковка файлов", "Extraction de fichiers"]),
    ("Extras that run outside the pages.", ["页面之外运行的附加功能。", "ページ以外で動く追加機能です。", "페이지 밖에서 동작하는 추가 기능입니다.", "ฟีเจอร์เสริมที่ทำงานนอกหน้าต่างๆ", "Funciones extra fuera de las páginas.", "Extras que rodam fora das páginas.", "Extras außerhalb der Seiten.", "Дополнения вне страниц.", "Options hors des pages."]),
    ("Features", ["功能", "機能", "기능", "ฟีเจอร์", "Funciones", "Recursos", "Funktionen", "Функции", "Fonctions"]),
    ("Feels like", ["体感", "体感", "체감", "รู้สึกเหมือน", "Sensación", "Sensação", "Gefühlt", "Ощущается", "Ressenti"]),
    ("File downloads, copies and other running jobs", ["文件下载、复制和其他正在运行的任务", "ダウンロード、コピーなど実行中の処理", "다운로드, 복사 등 실행 중인 작업", "การดาวน์โหลด คัดลอก และงานอื่นที่กำลังทำ", "Descargas, copias y otras tareas activas", "Downloads, cópias e outras tarefas", "Downloads, Kopien und laufende Aufgaben", "Загрузки, копии и текущие задачи", "Téléchargements, copies et tâches en cours"]),
    ("Files", ["文件", "ファイル", "파일", "ไฟล์", "Archivos", "Arquivos", "Dateien", "Файлы", "Fichiers"]),
    ("Flat", ["平面玻璃", "フラット", "평면", "แบบเรียบ", "Plano", "Plano", "Flach", "Плоское", "Plat"]),
    ("Flat glass, on", ["平面玻璃，已开启", "フラットガラス、オン", "평면 유리, 켜짐", "กระจกเรียบ เปิดอยู่", "Cristal plano, sí", "Vidro plano, ativo", "Flachglas, an", "Плоское стекло, вкл.", "Verre plat, actif"]),
    ("Floats below the top edge", ["悬浮在屏幕上边缘下方", "画面上端から少し離れて表示", "화면 위쪽에서 살짝 떠 있음", "ลอยต่ำกว่าขอบบน", "Flota bajo el borde superior", "Flutua abaixo da borda", "Schwebt unter der Kante", "Парит под верхним краем", "Flotte sous le bord haut"]),
    ("Flush with the top edge", ["紧贴屏幕上边缘", "画面上端にぴったり表示", "화면 위쪽에 딱 붙음", "ติดขอบบนของจอ", "Pegado al borde superior", "Colado na borda superior", "Bündig am oberen Rand", "Вплотную к верхнему краю", "Collé au bord supérieur"]),
    ("Focus", ["专注", "集中", "집중", "โฟกัส", "Enfoque", "Foco", "Fokus", "Фокус", "Focus"]),
    ("Fog", ["雾", "霧", "안개", "หมอก", "Niebla", "Neblina", "Nebel", "Туман", "Brouillard"]),
    ("Follows the Windows primary display", ["始终跟随 Windows 主显示器", "常にWindowsのメインディスプレイに表示", "항상 Windows 주 모니터에 표시", "แสดงบนจอหลักของ Windows เสมอ", "Sigue la pantalla principal de Windows", "Segue o monitor principal do Windows", "Folgt dem primären Windows-Bildschirm", "Всегда на основном экране Windows", "Suit l'écran principal Windows"]),
    ("From", ["从", "開始", "시작", "จาก", "Desde", "De", "Von", "С", "De"]),
    ("Frosted glass effect", ["毛玻璃效果", "すりガラス効果", "반투명 유리 효과", "เอฟเฟกต์กระจกฝ้า", "Efecto de vidrio esmerilado", "Efeito de vidro fosco", "Milchglas-Effekt", "Эффект матового стекла", "Effet verre dépoli"]),
    ("Fully charged", ["已充满", "充電完了", "충전 완료", "ชาร์จเต็มแล้ว", "Carga completa", "Carga completa", "Voll geladen", "Полностью заряжено", "Chargée"]),
    ("Getting the sun's times…", ["正在获取日出日落时间…", "日の出・日の入りを取得中…", "일출·일몰 시간 가져오는 중…", "กำลังดึงเวลาดวงอาทิตย์…", "Obteniendo horas del sol…", "Obtendo horários do sol…", "Sonnenzeiten werden geladen…", "Загрузка времени солнца…", "Récupération du soleil…"]),
    ("Getting the weather…", ["正在获取天气…", "天気を取得中…", "날씨 가져오는 중…", "กำลังดึงข้อมูลอากาศ…", "Obteniendo el clima…", "Obtendo o clima…", "Wetter wird geladen…", "Загрузка погоды…", "Récupération de la météo…"]),
    ("Git", ["Git", "Git", "Git", "Git", "Git", "Git", "Git", "Git", "Git"]),
    ("Git add", ["Git add", "Git add", "Git add", "Git add", "Git add", "Git add", "Git add", "Git add", "Git add"]),
    ("Git branch", ["Git 分支", "Gitブランチ", "Git 브랜치", "สาขา Git", "Rama Git", "Branch Git", "Git-Branch", "Ветка Git", "Branche Git"]),
    ("Git commit", ["Git 提交", "Gitコミット", "Git 커밋", "Git commit", "Commit Git", "Commit Git", "Git-Commit", "Коммит Git", "Commit Git"]),
    ("Git diff", ["Git 差异", "Git差分", "Git 변경 비교", "Git diff", "Diff Git", "Diff Git", "Git-Diff", "Diff Git", "Diff Git"]),
    ("Git log", ["Git 历史", "Git履歴", "Git 기록", "ประวัติ Git", "Historial Git", "Histórico Git", "Git-Log", "История Git", "Historique Git"]),
    ("Git push", ["Git 推送", "Gitプッシュ", "Git 푸시", "Git push", "Push Git", "Push Git", "Git-Push", "Push Git", "Push Git"]),
    ("Git status", ["Git 状态", "Gitの状態", "Git 상태", "สถานะ Git", "Estado Git", "Status Git", "Git-Status", "Статус Git", "État Git"]),
    ("Git tag", ["Git 标签", "Gitタグ", "Git 태그", "แท็ก Git", "Etiqueta Git", "Tag Git", "Git-Tag", "Тег Git", "Tag Git"]),
    ("Git update", ["Git 更新", "Gitの更新", "Git 업데이트", "อัปเดต Git", "Actualizar Git", "Atualizar Git", "Git aktualisieren", "Обновить Git", "Mettre à jour Git"]),
    ("Glass blur", ["玻璃模糊度", "ガラスのぼかし", "유리 흐림", "ความเบลอของกระจก", "Desenfoque", "Desfoque", "Unschärfe", "Размытие", "Flou du verre"]),
    ("Glass off", ["玻璃已关闭", "ガラス効果オフ", "유리 효과 꺼짐", "ปิดกระจก", "Cristal off", "Vidro desligado", "Glas aus", "Стекло выкл.", "Verre désactivé"]),
    ("Glass style", ["玻璃样式", "ガラスのスタイル", "유리 스타일", "สไตล์กระจก", "Estilo de cristal", "Estilo do vidro", "Glas-Stil", "Стиль стекла", "Style du verre"]),
    ("Glass tone", ["玻璃色调", "ガラスの色調", "유리 색조", "โทนสีกระจก", "Tono del cristal", "Tom do vidro", "Glaston", "Оттенок стекла", "Teinte du verre"]),
    ("Goal", ["目标", "目標", "목표", "เป้าหมาย", "Meta", "Meta", "Ziel", "Цель", "Objectif"]),
    ("Goal of {0} L reached today", ["今天已达到 {0} L 目标", "今日の目標 {0} L を達成", "오늘 목표 {0} L 달성", "วันนี้ครบเป้าหมาย {0} ลิตรแล้ว", "Meta de {0} L alcanzada hoy", "Meta de {0} L atingida hoje", "Tagesziel {0} L erreicht", "Цель {0} л на сегодня достигнута", "Objectif de {0} L atteint"]),
    ("Google Play", ["Google Play", "Google Play", "Google Play", "Google Play", "Google Play", "Google Play", "Google Play", "Google Play", "Google Play"]),
    ("Grant permission", ["授予权限", "権限の付与", "권한 부여", "ให้สิทธิ์", "Conceder permiso", "Conceder permissão", "Recht erteilen", "Выдать право", "Accorder la permission"]),
    ("Health", ["健康", "健康", "건강", "สุขภาพ", "Salud", "Saúde", "Gesundheit", "Здоровье", "Santé"]),
    ("Hide Windows volume popup", ["隐藏 Windows 音量弹窗", "Windowsの音量表示を隠す", "Windows 볼륨 팝업 숨기기", "ซ่อนแถบเสียงของ Windows", "Ocultar volumen de Windows", "Ocultar volume do Windows", "Windows-Lautstärke ausblenden", "Скрыть окно громкости Windows", "Masquer le volume Windows"]),
    ("High", ["最高", "最高", "최고", "สูงสุด", "Máx", "Máx", "Hoch", "Макс.", "Max"]),
    ("How PUW Notch runs on this PC.", ["PUW Notch 在此电脑上的运行方式。", "このPCでのPUW Notchの動作です。", "이 PC에서 PUW Notch가 실행되는 방식입니다.", "วิธีที่ PUW Notch ทำงานบนเครื่องนี้", "Cómo funciona PUW Notch en este PC.", "Como o PUW Notch roda neste PC.", "So läuft PUW Notch auf diesem PC.", "Как PUW Notch работает на этом ПК.", "Fonctionnement sur ce PC."]),
    ("How the notch is set up now. Click a card to change that part.", ["刘海的当前设置。点击卡片即可修改对应部分。", "現在のノッチの設定です。カードをクリックすると変更できます。", "현재 노치 설정입니다. 카드를 누르면 해당 항목을 바꿀 수 있습니다.", "การตั้งค่าปัจจุบันของน็อตช์ คลิกการ์ดเพื่อเปลี่ยนส่วนนั้น", "Configuración actual del notch. Clic para cambiar.", "Configuração atual do notch. Clique para mudar.", "Aktuelle Notch-Einstellungen. Zum Ändern klicken.", "Текущие настройки выреза. Нажмите для изменения.", "Réglages actuels du notch. Cliquez pour modifier."]),
    ("Idle robot", ["空闲机器人", "待機中のロボット", "대기 로봇", "หุ่นยนต์ตอนว่าง", "Robot inactivo", "Robô ocioso", "Ruhe-Roboter", "Робот в покое", "Robot au repos"]),
    ("If PUW Notch helps, buy the author a coffee.", ["如果 PUW Notch 对你有帮助，请作者喝杯咖啡吧。", "PUW Notchが役に立ったら、作者にコーヒーを一杯どうぞ。", "PUW Notch가 도움이 됐다면 제작자에게 커피 한 잔 사 주세요.", "ถ้า PUW Notch มีประโยชน์ เลี้ยงกาแฟผู้พัฒนาสักแก้ว", "Si PUW Notch te ayuda, invita un café al autor.", "Se o PUW Notch ajuda, pague um café ao autor.", "Wenn PUW Notch hilft, spendier dem Autor einen Kaffee.", "Если PUW Notch полезен, угостите автора кофе.", "Si PUW Notch vous aide, offrez un café à l'auteur."]),
    ("In progress…", ["进行中…", "処理中…", "진행 중…", "กำลังดำเนินการ…", "En curso…", "Em andamento…", "Läuft…", "Выполняется…", "En cours…"]),
    ("In the app", ["在应用中", "アプリで回答", "앱에서", "ในแอป", "En la app", "No app", "In der App", "В приложении", "Dans l'app"]),
    ("In {0} min", ["{0} 分钟后", "あと{0}分", "{0}분 후", "อีก {0} นาที", "En {0} min", "Em {0} min", "In {0} Min.", "Через {0} мин", "Dans {0} min"]),
    ("Install", ["安装", "インストール", "설치", "ติดตั้ง", "Instalar", "Instalar", "Installieren", "Установить", "Installer"]),
    ("It's time", ["时间到", "時間です", "시간이 됐습니다", "ถึงเวลาแล้ว", "Es la hora", "Está na hora", "Es ist Zeit", "Пора", "C'est l'heure"]),
    ("Just a thin line at rest", ["空闲时只显示一条细线", "待機中は細い線だけ表示", "쉴 때는 얇은 선만 표시", "เหลือแค่เส้นบางตอนพัก", "Solo una línea fina en reposo", "Só uma linha fina em repouso", "Nur eine feine Linie in Ruhe", "Только тонкая линия в покое", "Une fine ligne au repos"]),
    ("Keyboard", ["键盘", "キーボード", "키보드", "คีย์บอร์ด", "Teclado", "Teclado", "Tastatur", "Клавиатура", "Clavier"]),
    ("Language", ["语言", "言語", "언어", "ภาษา", "Idioma", "Idioma", "Sprache", "Язык", "Langue"]),
    ("Late", ["逾期", "遅れ", "지남", "เลยเวลา", "Tarde", "Atraso", "Spät", "Поздно", "Retard"]),
    ("Later", ["稍后", "後で", "나중에", "ไว้ทีหลัง", "Luego", "Depois", "Später", "Позже", "Plus tard"]),
    ("Light", ["浅色", "ライト", "밝게", "สว่าง", "Claro", "Claro", "Hell", "Светлая", "Clair"]),
    ("Light, written in Rust, no WebView", ["轻量，使用 Rust 编写，不含 WebView", "軽量、Rust製、WebViewなし", "가벼움, Rust로 제작, WebView 없음", "เบา เขียนด้วย Rust ไม่ใช้ WebView", "Ligero, escrito en Rust, sin WebView", "Leve, escrito em Rust, sem WebView", "Leicht, in Rust, ohne WebView", "Лёгкий, на Rust, без WebView", "Léger, écrit en Rust, sans WebView"]),
    ("Limit almost used", ["额度即将用完", "上限まであとわずか", "한도 거의 소진", "ใกล้ครบขีดจำกัด", "Límite casi agotado", "Limite quase esgotado", "Limit fast erreicht", "Лимит почти исчерпан", "Limite presque atteinte"]),
    ("Limits", ["额度", "利用上限", "사용 한도", "ขีดจำกัด", "Límites", "Limites", "Limits", "Лимиты", "Limites"]),
    ("Limits from the Claude app, Codex and Antigravity are read on their own, nothing to turn on", ["自动读取 Claude 应用、Codex 和 Antigravity 的额度，无需开启任何选项", "Claudeアプリ、Codex、Antigravityの上限は自動で読み取ります。設定は不要です", "Claude 앱, Codex, Antigravity의 한도는 자동으로 읽으므로 따로 켤 것이 없습니다", "อ่านขีดจำกัดของแอป Claude, Codex และ Antigravity ให้เอง ไม่ต้องเปิดอะไร", "Los límites de Claude, Codex y Antigravity se leen solos, sin activar nada", "Os limites do Claude, Codex e Antigravity são lidos sozinhos", "Limits von Claude, Codex und Antigravity werden automatisch gelesen", "Лимиты Claude, Codex и Antigravity читаются автоматически", "Les limites de Claude, Codex et Antigravity sont lues automatiquement"]),
    ("Liquid Glass", ["Liquid Glass", "Liquid Glass", "Liquid Glass", "Liquid Glass", "Liquid Glass", "Liquid Glass", "Liquid Glass", "Liquid Glass", "Liquid Glass"]),
    ("Liquid Glass, on", ["Liquid Glass，已开启", "Liquid Glass、オン", "Liquid Glass, 켜짐", "Liquid Glass เปิดอยู่", "Liquid Glass, sí", "Liquid Glass, ativo", "Liquid Glass, an", "Liquid Glass, вкл.", "Liquid Glass, actif"]),
    ("Live activities", ["实时活动", "ライブアクティビティ", "실시간 활동", "กิจกรรมสด", "Actividades en vivo", "Atividades ao vivo", "Live-Aktivitäten", "Живые события", "Activités en direct"]),
    ("Live preview", ["实时预览", "ライブプレビュー", "실시간 미리보기", "ตัวอย่างสด", "Vista previa", "Prévia ao vivo", "Live-Vorschau", "Предпросмотр", "Aperçu en direct"]),
    ("Long break", ["长休息", "長休憩", "긴 휴식", "พักยาว", "Descanso largo", "Pausa longa", "Lange Pause", "Длинный перерыв", "Longue pause"]),
    ("Look", ["外观", "外観", "모양", "รูปลักษณ์", "Aspecto", "Visual", "Aussehen", "Вид", "Apparence"]),
    ("Looking for the city…", ["正在查找城市…", "都市を検索中…", "도시 찾는 중…", "กำลังค้นหาเมือง…", "Buscando ciudad…", "Buscando cidade…", "Stadt wird gesucht…", "Поиск города…", "Recherche de la ville…"]),
    ("Low battery", ["电量低", "バッテリー低下", "배터리 부족", "แบตเตอรี่อ่อน", "Batería baja", "Bateria fraca", "Akku schwach", "Низкий заряд", "Batterie faible"]),
    ("Low battery, charge soon", ["电量低，请尽快充电", "バッテリー低下、充電してください", "배터리 부족, 곧 충전하세요", "แบตเตอรี่อ่อน ควรชาร์จเร็วๆ นี้", "Batería baja, carga pronto", "Bateria fraca, carregue logo", "Akku schwach, bald laden", "Низкий заряд, пора зарядить", "Batterie faible, chargez bientôt"]),
    ("Lunar", ["农历", "旧暦", "음력", "จันทรคติ", "Lunar", "Lunar", "Mond", "Лунный", "Lunaire"]),
    ("Lunar month {0}", ["农历{0}月", "旧暦 {0}月", "음력 {0}월", "จันทรคติ เดือน {0}", "Mes lunar {0}", "Mês lunar {0}", "Mondmonat {0}", "Лунный месяц {0}", "Mois lunaire {0}"]),
    ("Lunar {0}/{1}", ["农历 {1}/{0}", "旧暦 {1}/{0}", "음력 {1}/{0}", "จันทรคติ {0}/{1}", "Lunar {0}/{1}", "Lunar {0}/{1}", "Mond {0}/{1}", "Лун. {0}/{1}", "Lunaire {0}/{1}"]),
    ("Lyrics", ["歌词", "歌詞", "가사", "เนื้อเพลง", "Letras", "Letras", "Songtext", "Текст", "Paroles"]),
    ("Mic off", ["麦克风已关闭", "マイク オフ", "마이크 꺼짐", "ปิดไมค์แล้ว", "Micrófono desactivado", "Microfone desligado", "Mikrofon aus", "Микрофон выкл.", "Micro coupé"]),
    ("Mic on", ["麦克风已开启", "マイク オン", "마이크 켜짐", "เปิดไมค์แล้ว", "Micrófono activado", "Microfone ligado", "Mikrofon an", "Микрофон вкл.", "Micro activé"]),
    ("Minimal notch", ["极简刘海", "ミニマルノッチ", "미니멀 노치", "น็อตช์แบบมินิมอล", "Notch mínimo", "Notch mínimo", "Minimale Notch", "Минимальный вырез", "Notch minimal"]),
    ("Mobile data", ["移动数据", "モバイルデータ", "모바일 데이터", "ข้อมูลมือถือ", "Datos móviles", "Dados móveis", "Mobile Daten", "Моб. данные", "Données mobiles"]),
    ("Month", ["每月", "毎月", "매월", "เดือน", "Mes", "Mês", "Monat", "Месяц", "Mois"]),
    ("Move", ["移动", "移動", "이동", "ย้าย", "Mover", "Mover", "Verschieben", "Перенос", "Déplacer"]),
    ("Move file", ["移动文件", "ファイル移動", "파일 이동", "ย้ายไฟล์", "Mover archivo", "Mover arquivo", "Datei verschieben", "Переместить файл", "Déplacer fichier"]),
    ("Moving files", ["正在移动文件", "ファイルを移動中", "파일 이동 중", "กำลังย้ายไฟล์", "Moviendo archivos", "Movendo arquivos", "Dateien verschieben", "Перенос файлов", "Déplacement de fichiers"]),
    ("Music", ["音乐", "音楽", "음악", "เพลง", "Música", "Música", "Musik", "Музыка", "Musique"]),
    ("Muted", ["已静音", "ミュート中", "음소거됨", "ปิดเสียงแล้ว", "Silenciado", "Silenciado", "Stumm", "Без звука", "Muet"]),
    ("Nearby devices", ["附近的设备", "近くのデバイス", "주변 기기", "อุปกรณ์ใกล้เคียง", "Dispositivos cercanos", "Dispositivos próximos", "Geräte in der Nähe", "Устройства рядом", "Appareils à proximité"]),
    ("Network", ["网络", "ネットワーク", "네트워크", "เครือข่าย", "Red", "Rede", "Netzwerk", "Сеть", "Réseau"]),
    ("Network connection", ["网络连接", "ネットワーク接続", "네트워크 연결", "การเชื่อมต่อเครือข่าย", "Conexión de red", "Conexão de rede", "Netzwerkverbindung", "Сетевое подключение", "Connexion réseau"]),
    ("Next", ["下一首", "次の曲", "다음 곡", "เพลงถัดไป", "Siguiente", "Próxima", "Weiter", "След.", "Suivant"]),
    ("Next segment", ["下一段", "次の区間へ", "다음 구간", "ช่วงถัดไป", "Siguiente tramo", "Próxima etapa", "Nächster Abschnitt", "Следующий этап", "Étape suivante"]),
    ("Next:", ["接下来：", "次:", "다음:", "ถัดไป:", "Siguiente:", "Próximo:", "Nächstes:", "Далее:", "Suivant :"]),
    ("Nine pages: music, notes, tasks, weather, calendar, AI limits", ["九个页面：音乐、备忘、任务、天气、日历、AI 额度等", "9つのページ: 音楽、メモ、タスク、天気、カレンダー、AI上限など", "아홉 페이지: 음악, 메모, 할 일, 날씨, 캘린더, AI 한도 등", "เก้าหน้า: เพลง โน้ต งาน อากาศ ปฏิทิน ขีดจำกัด AI", "Nueve páginas: música, notas, tareas, clima, calendario e IA", "Nove páginas: música, notas, tarefas, clima, calendário e IA", "Neun Seiten: Musik, Notizen, Aufgaben, Wetter, Kalender, KI", "Девять страниц: музыка, заметки, задачи, погода, календарь, ИИ", "Neuf pages : musique, notes, tâches, météo, calendrier, IA"]),
    ("No Claude, Codex or Antigravity found on this PC", ["此电脑上未找到 Claude、Codex 或 Antigravity", "このPCにClaude、Codex、Antigravityが見つかりません", "이 PC에서 Claude, Codex, Antigravity를 찾을 수 없음", "ไม่พบ Claude, Codex หรือ Antigravity ในเครื่องนี้", "No se encontró Claude, Codex ni Antigravity", "Claude, Codex ou Antigravity não encontrados", "Kein Claude, Codex oder Antigravity gefunden", "Claude, Codex и Antigravity не найдены", "Aucun Claude, Codex ou Antigravity trouvé"]),
    ("No devices nearby", ["附近没有设备", "近くにデバイスなし", "주변 기기 없음", "ไม่พบอุปกรณ์ใกล้เคียง", "Sin dispositivos cerca", "Nenhum dispositivo perto", "Keine Geräte in der Nähe", "Рядом нет устройств", "Aucun appareil proche"]),
    ("No internet", ["无互联网连接", "インターネット接続なし", "인터넷 없음", "ไม่มีอินเทอร์เน็ต", "Sin internet", "Sem internet", "Kein Internet", "Нет интернета", "Pas d'internet"]),
    ("No lyrics for this song", ["这首歌没有歌词", "この曲の歌詞はありません", "이 곡의 가사가 없습니다", "ไม่มีเนื้อเพลงนี้", "Sin letra para esta canción", "Sem letra para esta música", "Kein Songtext verfügbar", "Нет текста для этой песни", "Pas de paroles pour ce titre"]),
    ("No notes yet", ["还没有备忘", "メモはまだありません", "아직 메모가 없습니다", "ยังไม่มีโน้ต", "Aún no hay notas", "Ainda sem notas", "Noch keine Notizen", "Заметок пока нет", "Aucune note"]),
    ("No notifications", ["没有通知", "通知はありません", "알림 없음", "ไม่มีการแจ้งเตือน", "Sin notificaciones", "Sem notificações", "Keine Benachrichtigungen", "Нет уведомлений", "Aucune notification"]),
    ("No rim, blurred only", ["无边框，仅模糊", "縁なし、ぼかしのみ", "테두리 없이 흐림만", "ไม่มีขอบ เบลออย่างเดียว", "Sin borde, solo desenfoque", "Sem borda, só desfoque", "Ohne Rand, nur Unschärfe", "Без рамки, только размытие", "Sans bord, flou seul"]),
    ("No tasks yet", ["还没有任务", "タスクはまだありません", "아직 할 일이 없습니다", "ยังไม่มีงาน", "Aún no hay tareas", "Ainda sem tarefas", "Noch keine Aufgaben", "Задач пока нет", "Aucune tâche"]),
    ("Node", ["Node", "Node", "Node", "Node", "Node", "Node", "Node", "Node", "Node"]),
    ("Not found:", ["未找到：", "見つかりません:", "찾을 수 없음:", "ไม่พบ:", "No encontrado:", "Não encontrado:", "Nicht gefunden:", "Не найдено:", "Introuvable :"]),
    ("Not yet", ["未完成", "まだ", "아직", "ยังไม่ทำ", "Aún no", "Ainda não", "Noch nicht", "Не готово", "Pas encore"]),
    ("Notch style", ["刘海样式", "ノッチのスタイル", "노치 스타일", "สไตล์น็อตช์", "Estilo del notch", "Estilo do notch", "Notch-Stil", "Стиль выреза", "Style du notch"]),
    ("Note reminder", ["备忘提醒", "メモのリマインダー", "메모 알림", "เตือนโน้ต", "Recordatorio de nota", "Lembrete de nota", "Notiz-Erinnerung", "Напоминание заметки", "Rappel de note"]),
    ("Notes", ["备忘", "メモ", "메모", "โน้ต", "Notas", "Notas", "Notizen", "Заметки", "Notes"]),
    ("Nothing coming up", ["没有即将到来的任务", "今後の予定はありません", "예정된 할 일 없음", "ไม่มีงานที่จะถึง", "Nada próximo", "Nada por vir", "Nichts geplant", "Ничего не намечено", "Rien à venir"]),
    ("Nothing playing", ["没有正在播放的歌曲", "再生中の曲はありません", "재생 중인 곡 없음", "ไม่มีเพลงเล่นอยู่", "Nada sonando", "Nada tocando", "Keine Wiedergabe", "Ничего не играет", "Rien en lecture"]),
    ("Nothing today", ["今天没有任务", "今日はなし", "오늘은 없음", "วันนี้ไม่มีงาน", "Nada hoy", "Nada hoje", "Heute nichts", "На сегодня пусто", "Rien aujourd'hui"]),
    ("Notifications", ["通知", "通知", "알림", "การแจ้งเตือน", "Notificaciones", "Notificações", "Meldungen", "Уведомления", "Notifications"]),
    ("Now", ["现在", "今", "지금", "ตอนนี้", "Ahora", "Agora", "Jetzt", "Сейчас", "Maint."]),
    ("Off", ["关闭", "オフ", "꺼짐", "ปิด", "Off", "Off", "Aus", "Выкл.", "Off"]),
    ("Old {0}", ["{0}前的数据", "{0}前のデータ", "{0} 전 데이터", "ข้อมูลเมื่อ {0}ก่อน", "Hace {0}", "Há {0}", "Vor {0}", "{0} назад", "Il y a {0}"]),
    ("On", ["开启", "オン", "켜짐", "เปิด", "On", "On", "An", "Вкл.", "On"]),
    ("On battery", ["正在使用电池", "バッテリー駆動中", "배터리 사용 중", "กำลังใช้แบตเตอรี่", "Con batería", "Na bateria", "Im Akkubetrieb", "От батареи", "Sur batterie"]),
    ("Once", ["一次", "1回", "한 번", "1 ครั้ง", "Una vez", "Uma vez", "Einmal", "Один раз", "Une fois"]),
    ("Only the notch shows the volume banner", ["只由刘海显示音量横幅", "音量はノッチのバナーだけに表示", "노치에만 볼륨 배너 표시", "แสดงแบนเนอร์เสียงบนน็อตช์เท่านั้น", "Solo el notch muestra el volumen", "Só o notch mostra o volume", "Nur die Notch zeigt die Lautstärke", "Громкость только в вырезе", "Seul le notch affiche le volume"]),
    ("Open Antigravity to count", ["打开 Antigravity 以开始统计", "Antigravityを開くと集計します", "Antigravity를 열면 집계합니다", "เปิด Antigravity เพื่อเริ่มนับ", "Abre Antigravity para contar", "Abra o Antigravity para contar", "Antigravity öffnen zum Zählen", "Откройте Antigravity для учёта", "Ouvrez Antigravity pour compter"]),
    ("Open Codex and use it once to count", ["打开并使用一次 Codex 以开始统计", "Codexを開いて一度使うと集計します", "Codex를 열어 한 번 사용하면 집계합니다", "เปิด Codex แล้วใช้หนึ่งครั้งเพื่อเริ่มนับ", "Abre Codex y úsalo una vez", "Abra o Codex e use uma vez", "Codex öffnen und einmal nutzen", "Откройте Codex и используйте раз", "Ouvrez Codex une fois pour compter"]),
    ("Open GitHub", ["打开 GitHub", "GitHubを開く", "GitHub 열기", "เปิด GitHub", "Abrir GitHub", "Abrir GitHub", "GitHub öffnen", "Открыть GitHub", "Ouvrir GitHub"]),
    ("Open LocalSend on the same Wi-Fi", ["在同一 Wi-Fi 下打开 LocalSend", "同じWi-FiでLocalSendを開く", "같은 Wi-Fi에서 LocalSend 열기", "เปิด LocalSend บน Wi-Fi เดียวกัน", "Abre LocalSend en el mismo Wi-Fi", "Abra o LocalSend no mesmo Wi-Fi", "LocalSend im selben WLAN öffnen", "Откройте LocalSend в той же Wi-Fi", "Ouvrez LocalSend sur le même Wi-Fi"]),
    ("Open the GitHub page?", ["打开 GitHub 页面？", "GitHubのページを開きますか？", "GitHub 페이지를 열까요?", "เปิดหน้า GitHub ไหม?", "¿Abrir la página de GitHub?", "Abrir a página do GitHub?", "GitHub-Seite öffnen?", "Открыть страницу GitHub?", "Ouvrir la page GitHub ?"]),
    ("Open the usage popup in the Claude app (or use Claude Code in a terminal) to count", ["在 Claude 应用中打开用量窗口（或在终端使用 Claude Code）以开始统计", "Claudeアプリで使用量を開く（またはターミナルでClaude Codeを使う）と集計します", "Claude 앱에서 사용량 창을 열거나 터미널에서 Claude Code를 쓰면 집계합니다", "เปิดหน้าต่างการใช้งานในแอป Claude (หรือใช้ Claude Code ในเทอร์มินัล) เพื่อเริ่มนับ", "Abre el uso en Claude (o usa Claude Code) para contar", "Abra o uso no Claude (ou use Claude Code) para contar", "Nutzung in Claude öffnen (oder Claude Code nutzen)", "Откройте лимиты в Claude (или Claude Code) для учёта", "Ouvrez l'usage dans Claude (ou Claude Code) pour compter"]),
    ("Opens when you sign in", ["登录时自动打开", "サインイン時に自動で起動", "로그인할 때 자동 실행", "เปิดเองเมื่อลงชื่อเข้าใช้", "Se abre al iniciar sesión", "Abre ao fazer login", "Startet bei der Anmeldung", "Открывается при входе", "S'ouvre à la connexion"]),
    ("Overview", ["概览", "概要", "개요", "ภาพรวม", "Resumen", "Visão geral", "Übersicht", "Обзор", "Aperçu"]),
    ("Pages", ["页面", "ページ", "페이지", "หน้า", "Páginas", "Páginas", "Seiten", "Страницы", "Pages"]),
    ("Pages shown", ["显示的页面", "表示ページ", "표시 페이지", "หน้าที่แสดง", "Páginas visibles", "Páginas visíveis", "Sichtbare Seiten", "Показанные страницы", "Pages affichées"]),
    ("Partly cloudy", ["少云", "晴れ時々くもり", "구름 조금", "มีเมฆบางส่วน", "Parcialmente nublado", "Parcialmente nublado", "Teils bewölkt", "Переменная облачность", "Peu nuageux"]),
    ("Past due time", ["已过截止时间", "期限時刻を過ぎました", "마감 시간 지남", "เลยเวลากำหนดแล้ว", "Hora vencida", "Prazo vencido", "Frist abgelaufen", "Срок истёк", "Échéance dépassée"]),
    ("Paste", ["粘贴", "貼り付け", "붙여넣기", "วาง", "Pegar", "Colar", "Einfügen", "Вставить", "Coller"]),
    ("Per drink", ["每次", "1回量", "한 번에", "ต่อครั้ง", "Por toma", "Por vez", "Pro Glas", "За раз", "Par prise"]),
    ("Pick device on right", ["在右侧选择设备", "右側で端末を選択", "오른쪽에서 기기 선택", "เลือกอุปกรณ์ทางขวา", "Elige dispositivo a la derecha", "Escolha o dispositivo à direita", "Gerät rechts wählen", "Выберите устройство справа", "Choisissez un appareil à droite"]),
    ("Pick file", ["选择文件", "ファイル選択", "파일 선택", "เลือกไฟล์", "Elegir archivo", "Escolher arquivo", "Datei wählen", "Выбрать файл", "Choisir fichier"]),
    ("Pick the pages that show when the notch opens. At least one always stays.", ["选择展开刘海时显示的页面，至少保留一个。", "ノッチを開いたときに表示するページを選びます。1つ以上は必ず残ります。", "노치를 열 때 표시할 페이지를 고르세요. 하나 이상은 항상 남습니다.", "เลือกหน้าที่จะแสดงเมื่อเปิดน็อตช์ ต้องเหลืออย่างน้อยหนึ่งหน้า", "Elige las páginas al abrir el notch. Siempre queda al menos una.", "Escolha as páginas ao abrir o notch. Pelo menos uma fica ativa.", "Seiten beim Öffnen der Notch wählen. Mindestens eine bleibt.", "Выберите страницы выреза. Хотя бы одна всегда остаётся.", "Choisissez les pages du notch. Au moins une reste active."]),
    ("Pill", ["胶囊", "カプセル型", "알약형", "แบบแคปซูล", "Píldora", "Pílula", "Pille", "Пилюля", "Pilule"]),
    ("Play / Pause", ["播放 / 暂停", "再生 / 一時停止", "재생 / 일시정지", "เล่น / หยุดชั่วคราว", "Reproducir / Pausa", "Tocar / Pausar", "Play / Pause", "Пуск / Пауза", "Lecture / Pause"]),
    ("Playing", ["正在播放", "再生中", "재생 중", "กำลังเล่น", "Reproduciendo", "Tocando", "Läuft", "Играет", "En lecture"]),
    ("Plug in now", ["请立即充电", "今すぐ充電してください", "지금 충전하세요", "เสียบชาร์จทันที", "Conecta el cargador ya", "Conecte o carregador", "Jetzt laden", "Подключите зарядку", "Branchez maintenant"]),
    ("Plug in soon", ["请尽快充电", "早めに充電してください", "곧 충전하세요", "ควรเสียบชาร์จ", "Conecta pronto", "Conecte em breve", "Bald laden", "Скоро зарядите", "Branchez bientôt"]),
    ("PowerShell", ["PowerShell", "PowerShell", "PowerShell", "PowerShell", "PowerShell", "PowerShell", "PowerShell", "PowerShell", "PowerShell"]),
    ("Preparing files", ["正在准备文件", "ファイルを準備中", "파일 준비 중", "กำลังเตรียมไฟล์", "Preparando archivos", "Preparando arquivos", "Dateien vorbereiten", "Подготовка файлов", "Préparation"]),
    ("Press start for a new cycle", ["按开始进入新的周期", "開始を押すと新しいサイクルへ", "시작을 누르면 새 주기가 시작됩니다", "กดเริ่มเพื่อเริ่มรอบใหม่", "Pulsa iniciar para otro ciclo", "Clique em iniciar para novo ciclo", "Start für neuen Zyklus drücken", "Нажмите старт для нового цикла", "Lancez pour un nouveau cycle"]),
    ("Previous", ["上一首", "前の曲", "이전 곡", "เพลงก่อนหน้า", "Anterior", "Anterior", "Zurück", "Пред.", "Précédent"]),
    ("Primary", ["主显示器", "メインディスプレイ", "주 모니터", "จอหลัก", "Principal", "Principal", "Primär", "Основной", "Principal"]),
    ("Python", ["Python", "Python", "Python", "Python", "Python", "Python", "Python", "Python", "Python"]),
    ("Python pkg", ["Python 包", "Pythonパッケージ", "Python 패키지", "แพ็กเกจ Python", "Paquete Python", "Pacote Python", "Python-Paket", "Пакет Python", "Paquet Python"]),
    ("Qtr", ["每季", "3か月", "분기", "3 ด.", "Trim.", "Trim.", "Quart.", "Кв.", "Trim."]),
    ("Question", ["问题", "質問", "질문", "คำถาม", "Pregunta", "Pergunta", "Frage", "Вопрос", "Question"]),
    ("Quick switches", ["快捷开关", "クイック設定", "빠른 설정", "สวิตช์ด่วน", "Ajustes rápidos", "Atalhos rápidos", "Schnellschalter", "Быстрые тумблеры", "Raccourcis"]),
    ("Quit", ["退出", "終了", "종료", "ออก", "Salir", "Sair", "Beenden", "Выход", "Quitter"]),
    ("Quit PUW Notch", ["退出 PUW Notch", "PUW Notchを終了", "PUW Notch 종료", "ออกจาก PUW Notch", "Salir de PUW Notch", "Sair do PUW Notch", "PUW Notch beenden", "Выйти из PUW Notch", "Quitter PUW Notch"]),
    ("Rain", ["雨", "雨", "비", "ฝนตก", "Lluvia", "Chuva", "Regen", "Дождь", "Pluie"]),
    ("Raised", ["立体玻璃", "立体", "입체", "แบบนูน", "Elevado", "Elevado", "Erhaben", "Объёмное", "Relief"]),
    ("Raised glass, on", ["立体玻璃，已开启", "立体ガラス、オン", "입체 유리, 켜짐", "กระจกนูน เปิดอยู่", "Cristal elevado, sí", "Vidro elevado, ativo", "Erhabenes Glas, an", "Объёмное стекло, вкл.", "Verre relief, actif"]),
    ("Raised or flat glass, light or dark with Windows", ["立体或平面玻璃，随 Windows 切换浅色或深色", "立体またはフラットなガラス、明暗はWindowsに連動", "입체 또는 평면 유리, Windows에 맞춰 밝게 또는 어둡게", "กระจกนูนหรือเรียบ สว่างหรือมืดตาม Windows", "Cristal elevado o plano, claro u oscuro con Windows", "Vidro elevado ou plano, claro ou escuro com Windows", "Erhabenes oder flaches Glas, hell/dunkel mit Windows", "Объёмное или плоское стекло, тема Windows", "Verre relief ou plat, clair ou sombre avec Windows"]),
    ("Read file", ["读取文件", "ファイル読み取り", "파일 읽기", "อ่านไฟล์", "Leer archivo", "Ler arquivo", "Datei lesen", "Читать файл", "Lire fichier"]),
    ("Read outside project", ["读取项目外文件", "プロジェクト外の読み取り", "프로젝트 외부 읽기", "อ่านนอกโปรเจกต์", "Leer fuera", "Ler fora", "Extern lesen", "Читать вне проекта", "Lire hors projet"]),
    ("Ready", ["就绪", "準備完了", "준비됨", "พร้อม", "Listo", "Pronto", "Bereit", "Готово", "Prêt"]),
    ("Ready for {0} min of focus", ["准备专注 {0} 分钟", "{0}分間の集中を始めましょう", "{0}분 집중할 준비가 됐습니다", "พร้อมโฟกัส {0} นาที", "Listo para {0} min de enfoque", "Pronto para {0} min de foco", "Bereit für {0} Min. Fokus", "Готово к {0} мин фокуса", "Prêt pour {0} min de focus"]),
    ("Received {0} files to Downloads ({1})", ["已接收 {0} 个文件到“下载” ({1})", "{0}件のファイルをダウンロードに保存しました ({1})", "파일 {0}개를 다운로드 폴더에 받음 ({1})", "รับ {0} ไฟล์ลงใน Downloads แล้ว ({1})", "{0} archivos en Descargas ({1})", "{0} arquivos em Downloads ({1})", "{0} Dateien in Downloads ({1})", "Получено файлов: {0} ({1})", "{0} fichiers dans Téléchargements ({1})"]),
    ("Receiving…", ["正在接收…", "受信中…", "받는 중…", "กำลังรับ…", "Recibiendo…", "Recebendo…", "Empfange…", "Получение…", "Réception…"]),
    ("Remind", ["提醒", "通知", "알림", "เตือน", "Avisar", "Avisar", "Erinnern", "Напомн.", "Rappel"]),
    ("Remind before", ["提前提醒", "事前に通知", "미리 알림", "เตือนล่วงหน้า", "Avisar antes", "Avisar antes", "Vorher erinnern", "Напомнить за", "Rappeler avant"]),
    ("Remind in {0} min", ["{0} 分钟后提醒", "{0}分後に再通知", "{0}분 후 다시 알림", "เตือนอีกใน {0} นาที", "Avisar en {0} min", "Avisar em {0} min", "In {0} Min. erinnern", "Напомнить через {0} мин", "Rappel dans {0} min"]),
    ("Reminded {0} time · next {1}", ["已提醒 {0} 次 · 下次 {1}", "{0}回通知済み · 次回 {1}", "{0}번 알림 · 다음 {1}", "เตือนแล้ว {0} ครั้ง · ครั้งต่อไป {1}", "Avisado {0} vez · sig. {1}", "Avisado {0} vez · próx. {1}", "{0}x erinnert · nächstes {1}", "Напомнено {0} раз · след. {1}", "Rappelé {0} fois · suiv. {1}"]),
    ("Reminded {0} times · next {1}", ["已提醒 {0} 次 · 下次 {1}", "{0}回通知済み · 次回 {1}", "{0}번 알림 · 다음 {1}", "เตือนแล้ว {0} ครั้ง · ครั้งต่อไป {1}", "Avisado {0} veces · sig. {1}", "Avisado {0} vezes · próx. {1}", "{0}x erinnert · nächstes {1}", "Напомнено {0} раз · след. {1}", "Rappelé {0} fois · suiv. {1}"]),
    ("Repeat", ["重复", "繰り返し", "반복", "ทำซ้ำ", "Repetir", "Repetir", "Wiederholen", "Повтор", "Répéter"]),
    ("Reset", ["完成", "閉じる", "닫기", "เสร็จ", "Listo", "Feito", "Fertig", "Готово", "Terminé"]),
    ("Resets in {0}", ["{0}后重置", "{0}後にリセット", "{0} 후 초기화", "รีเซ็ตในอีก {0}", "Se reinicia en {0}", "Reinicia em {0}", "Reset in {0}", "Сброс через {0}", "Réinit. dans {0}"]),
    ("Restart this segment", ["重新开始本段", "この区間をやり直す", "이 구간 다시 시작", "เริ่มช่วงนี้ใหม่", "Reiniciar tramo", "Reiniciar etapa", "Abschnitt neu starten", "Начать этап заново", "Relancer l'étape"]),
    ("Rim and edge light", ["带边框和边缘光", "縁とエッジの光", "테두리와 가장자리 빛", "มีขอบและแสงที่ริม", "Borde y luz lateral", "Borda e luz lateral", "Rand und Kantenlicht", "Рамка и свет по краю", "Bord et reflet"]),
    ("Round {0} of 4", ["第 {0} 轮，共 4 轮", "ラウンド {0} / 4", "4라운드 중 {0}라운드", "รอบที่ {0} จาก 4", "Ronda {0} de 4", "Rodada {0} de 4", "Runde {0} von 4", "Раунд {0} из 4", "Cycle {0} sur 4"]),
    ("Run", ["运行", "実行", "실행", "รัน", "Ejecutar", "Executar", "Starten", "Запуск", "Lancer"]),
    ("Run Rust", ["运行 Rust", "Rustを実行", "Rust 실행", "รัน Rust", "Ejecutar Rust", "Executar Rust", "Rust starten", "Запуск Rust", "Lancer Rust"]),
    ("Run command", ["运行命令", "コマンド実行", "명령 실행", "รันคำสั่ง", "Ejecutar comando", "Executar comando", "Befehl ausführen", "Запуск команды", "Lancer commande"]),
    ("Run script", ["运行脚本", "スクリプト実行", "스크립트 실행", "รันสคริปต์", "Ejecutar script", "Executar script", "Skript ausführen", "Запуск скрипта", "Lancer script"]),
    ("Run task", ["运行任务", "タスク実行", "작업 실행", "รันงาน", "Ejecutar tarea", "Executar tarefa", "Aufgabe ausführen", "Запуск задачи", "Lancer tâche"]),
    ("Run tests", ["运行测试", "テスト実行", "테스트 실행", "รันเทสต์", "Ejecutar pruebas", "Executar testes", "Tests ausführen", "Запуск тестов", "Lancer tests"]),
    ("Saved monitor is disconnected. Showing on the primary display until it returns.", ["所选显示器已断开连接，将暂时在主显示器上显示，直到重新连接。", "選択したディスプレイが切断されています。再接続されるまでメインディスプレイに表示します。", "선택한 모니터가 연결 해제되어 다시 연결될 때까지 주 모니터에 표시합니다.", "จอที่เลือกไว้ไม่ได้เชื่อมต่อ จะแสดงบนจอหลักชั่วคราวจนกว่าจะเชื่อมต่อใหม่", "El monitor guardado está desconectado. Usando el principal.", "O monitor salvo está desconectado. Usando o principal.", "Gespeicherter Monitor getrennt. Zeige auf primärem Display.", "Сохранённый экран отключён. Показано на основном.", "Écran enregistré déconnecté. Affichage sur le principal."]),
    ("Scheduled", ["已安排", "予定済み", "예정됨", "กำหนดไว้", "Programado", "Agendado", "Geplant", "Запланировано", "Planifié"]),
    ("Search/list", ["搜索/列出", "検索/一覧", "검색/목록", "ค้นหา/แสดงรายการ", "Buscar/listar", "Buscar/listar", "Suchen/Listen", "Поиск/список", "Chercher/lister"]),
    ("Send", ["发送", "送信", "보내기", "ส่ง", "Enviar", "Enviar", "Senden", "Отправить", "Envoyer"]),
    ("Send failed", ["发送失败", "送信に失敗しました", "보내기 실패", "ส่งไม่สำเร็จ", "Error al enviar", "Falha ao enviar", "Senden fehlgeschlagen", "Ошибка отправки", "Échec d'envoi"]),
    ("Sending…", ["正在发送…", "送信中…", "보내는 중…", "กำลังส่ง…", "Enviando…", "Enviando…", "Sende…", "Отправка…", "Envoi…"]),
    ("Sent to {0}", ["已发送到 {0}", "{0} に送信しました", "{0}에 보냄", "ส่งถึง {0} แล้ว", "Enviado a {0}", "Enviado para {0}", "Gesendet an {0}", "Отправлено на {0}", "Envoyé à {0}"]),
    ("Settings…", ["设置…", "設定…", "설정…", "การตั้งค่า…", "Ajustes…", "Ajustes…", "Einstellungen…", "Настройки…", "Réglages…"]),
    ("Short break", ["短休息", "小休憩", "짧은 휴식", "พักสั้น", "Descanso corto", "Pausa curta", "Kurze Pause", "Короткий перерыв", "Courte pause"]),
    ("Shown", ["已开启", "表示中", "표시 중", "ที่แสดงอยู่", "Visible", "Visível", "Sichtbar", "Показано", "Affiché"]),
    ("Shuffle", ["随机播放", "シャッフル", "셔플", "สุ่มเพลง", "Aleatorio", "Aleatório", "Zufällig", "Случайно", "Aléatoire"]),
    ("Snow", ["雪", "雪", "눈", "หิมะตก", "Nieve", "Neve", "Schnee", "Снег", "Neige"]),
    ("Solar", ["公历", "新暦", "양력", "สุริยคติ", "Solar", "Solar", "Solar", "Солнечный", "Solaire"]),
    ("Solar {0}/{1}", ["公历 {1}/{0}", "新暦 {1}/{0}", "양력 {1}/{0}", "สุริยคติ {0}/{1}", "Solar {0}/{1}", "Solar {0}/{1}", "Solar {0}/{1}", "Солн. {0}/{1}", "Solaire {0}/{1}"]),
    ("Soon", ["即将", "まもなく", "곧", "ใกล้แล้ว", "Pronto", "Em breve", "Bald", "Скоро", "Bientôt"]),
    ("Speaker", ["扬声器", "スピーカー", "스피커", "ลำโพง", "Altavoz", "Alto-falante", "Lautsprecher", "Динамик", "Haut-parleur"]),
    ("Stand up", ["起身", "立ち上がる", "일어서기", "ลุกยืน", "Levántate", "Levante-se", "Aufstehen", "Встаньте", "Levez-vous"]),
    ("Start / Pause", ["开始 / 暂停", "開始 / 一時停止", "시작 / 일시정지", "เริ่ม / หยุดชั่วคราว", "Iniciar / Pausa", "Iniciar / Pausar", "Start / Pause", "Старт / Пауза", "Démarrer / Pause"]),
    ("Start with Windows", ["随 Windows 启动", "Windowsと同時に起動", "Windows 시작 시 실행", "เริ่มพร้อม Windows", "Iniciar con Windows", "Iniciar com Windows", "Mit Windows starten", "Запускать с Windows", "Lancer avec Windows"]),
    ("Startup", ["开机", "起動時", "시작 시", "เปิดเครื่อง", "Inicio", "Início", "Start", "Запуск", "Démarrage"]),
    ("Storm", ["雷雨", "雷雨", "뇌우", "พายุฝน", "Tormenta", "Tempestade", "Gewitter", "Гроза", "Orage"]),
    ("Sunrise in {0}", ["{0} 后日出", "日の出まで {0}", "일출까지 {0}", "อีก {0} พระอาทิตย์ขึ้น", "Amanece en {0}", "Nascer do sol em {0}", "Sonnenaufgang in {0}", "Рассвет через {0}", "Lever dans {0}"]),
    ("Sunrise in {0} min", ["{0} 分钟后日出", "日の出まで{0}分", "일출까지 {0}분", "อีก {0} นาทีพระอาทิตย์ขึ้น", "Amanece en {0} min", "Sol nasce em {0} min", "Aufgang in {0} Min.", "Рассвет через {0} мин", "Lever dans {0} min"]),
    ("System", ["系统", "システム", "시스템", "ระบบ", "Sistema", "Sistema", "System", "Система", "Système"]),
    ("THIS WEEK", ["本周", "今週", "이번 주", "สัปดาห์นี้", "ESTA SEMANA", "ESTA SEMANA", "DIESE WOCHE", "ЭТА НЕДЕЛЯ", "CETTE SEMAINE"]),
    ("Take a {0} min break", ["休息 {0} 分钟", "{0}分休憩しましょう", "{0}분 쉬세요", "พัก {0} นาที", "Descansa {0} min", "Descanse {0} min", "{0} Min. Pause", "Перерыв {0} мин", "Pause de {0} min"]),
    ("Take a {0} min long break", ["长休息 {0} 分钟", "{0}分の長い休憩をどうぞ", "{0}분 길게 쉬세요", "พักยาว {0} นาที", "Descanso largo de {0} min", "Pausa longa de {0} min", "{0} Min. lange Pause", "Длинный перерыв {0} мин", "Longue pause de {0} min"]),
    ("Tap edit to add one", ["点击编辑按钮添加", "編集ボタンで追加", "편집 버튼을 눌러 추가", "กดปุ่มแก้ไขเพื่อเพิ่ม", "Toca editar para añadir", "Toque em editar para adicionar", "Zum Hinzufügen bearbeiten", "Нажмите правку для добавления", "Cliquez modifier pour ajouter"]),
    ("Task", ["任务", "タスク", "할 일", "งาน", "Tarea", "Tarefa", "Aufgabe", "Задача", "Tâche"]),
    ("Text", ["文本", "テキスト", "텍스트", "ข้อความ", "Texto", "Texto", "Text", "Текст", "Texte"]),
    ("The notch shape and frosted glass effect. See the change right below.", ["刘海的形状和毛玻璃效果，下方可即时预览。", "ノッチの形とすりガラス効果です。変更はすぐ下で確認できます。", "노치 모양과 반투명 유리 효과입니다. 바로 아래에서 확인하세요.", "รูปทรงน็อตช์และเอฟเฟกต์กระจกฝ้า ดูผลได้ทันทีด้านล่าง", "Forma del notch y efecto cristal. Mira el cambio abajo.", "Forma do notch e efeito vidro. Veja a mudança abaixo.", "Notch-Form und Milchglas-Effekt. Vorschau direkt darunter.", "Форма выреза и эффект стекла. Превью сразу ниже.", "Forme du notch et verre dépoli. Aperçu juste en dessous."]),
    ("The player did not take the command. Try again.", ["播放器未响应命令，请重试。", "プレーヤーが応答しませんでした。もう一度お試しください。", "플레이어가 명령을 받지 못했습니다. 다시 시도하세요.", "เครื่องเล่นไม่รับคำสั่ง ลองอีกครั้ง", "El reproductor no respondió. Reintenta.", "O player não respondeu. Tente de novo.", "Player reagierte nicht. Erneut versuchen.", "Плеер не ответил. Попробуйте снова.", "Le lecteur n'a pas répondu. Réessayez."]),
    ("The player gives no timeline", ["播放器未提供时间信息", "プレーヤーから時間情報を取得できません", "플레이어가 시간 정보를 제공하지 않음", "เครื่องเล่นไม่ได้ให้ข้อมูลเวลา", "El reproductor no da la duración", "O player não informa o tempo", "Kein Zeitverlauf vom Player", "Плеер не передаёт время", "Le lecteur ne donne pas la durée"]),
    ("The sun's path", ["太阳轨迹", "太陽の動き", "태양의 경로", "เส้นทางดวงอาทิตย์", "Recorrido solar", "Trajeto do sol", "Sonnenbahn", "Путь солнца", "Course du soleil"]),
    ("The user folder was not found", ["未找到用户文件夹", "ユーザーフォルダーが見つかりません", "사용자 폴더를 찾을 수 없음", "ไม่พบโฟลเดอร์ผู้ใช้", "No se halló la carpeta de usuario", "Pasta do usuário não encontrada", "Benutzerordner nicht gefunden", "Папка пользователя не найдена", "Dossier utilisateur introuvable"]),
    ("Thin prism lens glass", ["细边棱镜玻璃", "細い縁のプリズムレンズ", "얇은 테두리 프리즘 렌즈", "กระจกเลนส์ขอบบาง", "Lente prisma fina", "Lente prisma fina", "Dünnes Prismenglas", "Тонкая призма-линза", "Verre prisme fin"]),
    ("Timed notes also ring on time", ["带时间的备忘也会准时提醒", "時刻付きメモは時間ちょうどにも通知", "시간이 있는 메모는 정각에도 알림", "โน้ตที่มีเวลาจะเตือนตรงเวลาด้วย", "Las notas con hora avisan puntual", "Notas com hora avisam na hora", "Zeitnotizen erinnern pünktlich", "Заметки со временем звенят вовремя", "Les notes avec heure sonnent à l'heure"]),
    ("Tmrw", ["明天", "明日", "내일", "พรุ่งนี้", "Mañ.", "Amanhã", "Morg.", "Завтра", "Dem."]),
    ("To", ["到", "終了", "종료", "ถึง", "Hasta", "Até", "Bis", "До", "À"]),
    ("Try another spelling, or a nearby city", ["请尝试其他写法或附近的城市", "別の表記か近くの都市をお試しください", "다른 표기나 가까운 도시로 검색해 보세요", "ลองสะกดแบบอื่น หรือเมืองใกล้เคียง", "Prueba otra grafía o ciudad cercana", "Tente outra grafia ou cidade próxima", "Andere Schreibweise oder Ort testen", "Попробуйте другое написание или город", "Essayez une autre orthographe ou ville"]),
    ("Turn off for solid black", ["关闭则为纯黑背景", "オフにすると真っ黒な背景", "끄면 검은색 배경", "ปิดเพื่อใช้พื้นดำทึบ", "Desactiva para negro sólido", "Desative para preto sólido", "Aus für tiefes Schwarz", "Выкл. для чёрного фона", "Désactiver pour noir uni"]),
    ("Turned off {0}", ["已关闭 {0}", "{0} をオフにしました", "{0} 꺼짐", "ปิด {0} แล้ว", "{0} desactivado", "{0} desligado", "{0} aus", "{0} выключен", "{0} désactivé"]),
    ("Turned on {0}", ["已开启 {0}", "{0} をオンにしました", "{0} 켜짐", "เปิด {0} แล้ว", "{0} activado", "{0} ligado", "{0} an", "{0} включён", "{0} activé"]),
    ("Type a city (e.g. Hanoi, Da Nang)", ["输入城市（如：北京、上海）", "都市を入力（例: Tokyo、Osaka）", "도시 입력 (예: Seoul, Busan)", "พิมพ์ชื่อเมือง (เช่น กรุงเทพ, เชียงใหม่)", "Ciudad (ej. Madrid, México)", "Cidade (ex. São Paulo, Lisboa)", "Stadt (z. B. Berlin, Wien)", "Город (напр. Москва, Минск)", "Ville (ex. Paris, Lyon)"]),
    ("Type a city and press Enter", ["输入城市名后按 Enter", "都市名を入力してEnterを押す", "도시 이름을 입력하고 Enter를 누르세요", "พิมพ์ชื่อเมืองแล้วกด Enter", "Escribe una ciudad y pulsa Enter", "Digite uma cidade e aperte Enter", "Stadt eingeben und Enter drücken", "Введите город и нажмите Enter", "Tapez une ville puis Entrée"]),
    ("Type a task on the left", ["在左侧输入任务", "左側にタスクを入力", "왼쪽에 할 일을 입력", "พิมพ์งานทางซ้าย", "Escribe una tarea a la izquierda", "Digite uma tarefa à esquerda", "Aufgabe links eingeben", "Введите задачу слева", "Tapez une tâche à gauche"]),
    ("Type above and press Enter", ["在上方输入后按 Enter", "上に入力してEnterを押す", "위에 입력하고 Enter를 누르세요", "พิมพ์ด้านบนแล้วกด Enter", "Escribe arriba y pulsa Enter", "Digite acima e aperte Enter", "Oben eingeben und Enter drücken", "Введите выше и нажмите Enter", "Tapez ci-dessus puis Entrée"]),
    ("USB device", ["USB 设备", "USBデバイス", "USB 장치", "อุปกรณ์ USB", "Dispositivo USB", "Dispositivo USB", "USB-Gerät", "USB-устройство", "Périphérique USB"]),
    ("Unplugged", ["已拔下电源", "充電器を外しました", "충전기 분리됨", "ถอดที่ชาร์จแล้ว", "Desconectado", "Desconectado", "Getrennt", "Отключено", "Débranché"]),
    ("Used today: {0}% of the limit ({1})", ["今天已用额度的 {0}% ({1})", "今日は上限の{0}%を使用 ({1})", "오늘 한도의 {0}% 사용 ({1})", "วันนี้ใช้ไป {0}% ของขีดจำกัด ({1})", "Usado hoy: {0}% del límite ({1})", "Usado hoje: {0}% do limite ({1})", "Heute genutzt: {0}% ({1})", "Сегодня: {0}% лимита ({1})", "Utilisé aujourd'hui : {0}% ({1})"]),
    ("VPN connected", ["VPN 已连接", "VPN接続済み", "VPN 연결됨", "เชื่อมต่อ VPN แล้ว", "VPN conectada", "VPN conectada", "VPN verbunden", "VPN подключён", "VPN connecté"]),
    ("VPN off", ["VPN 已关闭", "VPN オフ", "VPN 꺼짐", "ปิด VPN แล้ว", "VPN desactivada", "VPN desligada", "VPN aus", "VPN выкл.", "VPN désactivé"]),
    ("Version", ["版本", "バージョン", "버전", "เวอร์ชัน", "Versión", "Versão", "Version", "Версия", "Version"]),
    ("Volume", ["音量", "音量", "볼륨", "ระดับเสียง", "Volumen", "Volume", "Lautstärke", "Громкость", "Volume"]),
    ("Water", ["喝水", "水分補給", "물 마시기", "ดื่มน้ำ", "Agua", "Água", "Wasser", "Вода", "Eau"]),
    ("Weather", ["天气", "天気", "날씨", "สภาพอากาศ", "Clima", "Clima", "Wetter", "Погода", "Météo"]),
    ("Week", ["每周", "毎週", "매주", "สัปดาห์", "Semana", "Semana", "Woche", "Неделя", "Semaine"]),
    ("Wi-Fi off", ["Wi-Fi 已关闭", "Wi-Fi オフ", "Wi-Fi 꺼짐", "ปิด Wi-Fi", "Wi-Fi desactivado", "Wi-Fi desligado", "WLAN aus", "Wi-Fi выкл.", "Wi-Fi désactivé"]),
    ("Wi-Fi on", ["Wi-Fi 已开启", "Wi-Fi オン", "Wi-Fi 켜짐", "เปิด Wi-Fi", "Wi-Fi activado", "Wi-Fi ligado", "WLAN an", "Wi-Fi вкл.", "Wi-Fi activé"]),
    ("Windows", ["跟随系统", "システム", "Windows 설정", "ตาม Windows", "Windows", "Windows", "Windows", "Windows", "Windows"]),
    ("With or without accents", ["也可以输入英文名", "英語名でも検索できます", "영어 이름으로도 검색됩니다", "ใช้ชื่อภาษาอังกฤษก็ได้", "Con o sin acentos", "Com ou sem acentos", "Mit oder ohne Umlaute", "С диакритикой или без", "Avec ou sans accents"]),
    ("Working on files", ["正在处理文件", "ファイルを処理中", "파일 처리 중", "กำลังจัดการไฟล์", "Procesando archivos", "Processando arquivos", "Dateien bearbeiten", "Обработка файлов", "Traitement de fichiers"]),
    ("Write file", ["写入文件", "ファイル書き込み", "파일 쓰기", "เขียนไฟล์", "Escribir archivo", "Gravar arquivo", "Datei schreiben", "Записать файл", "Écrire fichier"]),
    ("Write outside project", ["写入项目外文件", "プロジェクト外の書き込み", "프로젝트 외부 쓰기", "เขียนนอกโปรเจกต์", "Escribir fuera", "Gravar fora", "Extern schreiben", "Запись вне проекта", "Écrire hors projet"]),
    ("Yesterday", ["昨天", "昨日", "어제", "เมื่อวาน", "Ayer", "Ontem", "Gestern", "Вчера", "Hier"]),
    ("You can unplug", ["可以拔下电源了", "充電器を外せます", "충전기를 분리해도 됩니다", "ถอดที่ชาร์จได้", "Puedes desconectar", "Pode desconectar", "Ladegerät abziehen", "Можно отключить", "Vous pouvez débrancher"]),
    ("after hours", ["已过提醒时段", "通知時間外", "알림 시간 종료", "หมดเวลาเตือน", "fuera de horario", "fora do horário", "außerhalb der Zeit", "вне часов", "hors horaires"]),
    ("and press Enter", ["然后按 Enter", "Enterを押す", "Enter를 누르세요", "แล้วกด Enter", "y pulsa Enter", "e aperte Enter", "und Enter drücken", "и нажмите Enter", "puis Entrée"]),
    ("and {0} more", ["还有 {0} 项", "他 {0} 件", "외 {0}개", "และอีก {0} งาน", "y {0} más", "e mais {0}", "und {0} mehr", "и ещё {0}", "et {0} autres"]),
    ("away from the PC", ["已离开电脑", "離席中", "자리 비움", "ไม่อยู่ที่เครื่อง", "lejos del PC", "longe do PC", "nicht am PC", "не за ПК", "loin du PC"]),
    ("coming up", ["即将到期", "期限間近", "곧 마감", "ใกล้ครบกำหนด", "próximo", "próximo", "bald fällig", "скоро", "à venir"]),
    ("does not seem to be installed here (no config folder)", ["似乎未安装在此电脑上（没有配置文件夹）", "このPCにはインストールされていないようです（設定フォルダーなし）", "이 PC에 설치되어 있지 않은 것 같습니다 (설정 폴더 없음)", "ดูเหมือนยังไม่ได้ติดตั้งในเครื่องนี้ (ไม่พบโฟลเดอร์ตั้งค่า)", "no parece instalado aquí (sin carpeta de config)", "não parece instalado aqui (sem pasta de config)", "scheint hier nicht installiert (kein Konfig-Ordner)", "похоже, не установлено здесь (нет папки настроек)", "ne semble pas installé ici (dossier absent)"]),
    ("done", ["已完成", "完了", "완료", "เสร็จแล้ว", "hecho", "feito", "fertig", "готово", "fait"]),
    ("due", ["到期", "期限", "마감", "ครบกำหนด", "vence", "prazo", "fällig", "срок", "échu"]),
    ("failed", ["失败", "失敗", "실패", "ล้มเหลว", "falló", "falhou", "fehlgeschl.", "ошибка", "échoué"]),
    ("finished", ["已完成", "完了", "완료", "เสร็จแล้ว", "terminado", "concluído", "beendet", "готово", "terminé"]),
    ("goal reached", ["已达到目标", "目標達成", "목표 달성", "ครบเป้าหมาย", "meta alcanzada", "meta atingida", "Ziel erreicht", "цель достигнута", "objectif atteint"]),
    ("in {0}", ["{0}后", "あと{0}", "{0} 후", "อีก {0}", "en {0}", "em {0}", "in {0}", "через {0}", "dans {0}"]),
    ("is not UTF-8", ["不是 UTF-8", "は UTF-8 ではありません", "UTF-8이 아님", "ไม่ใช่ UTF-8", "no es UTF-8", "não é UTF-8", "ist kein UTF-8", "не в UTF-8", "n'est pas UTF-8"]),
    ("is not a JSON object", ["不是 JSON 对象", "は JSON オブジェクトではありません", "JSON 객체가 아님", "ไม่ใช่ออบเจกต์ JSON", "no es un objeto JSON", "não é um objeto JSON", "ist kein JSON-Objekt", "не объект JSON", "n'est pas un objet JSON"]),
    ("is not plain JSON", ["不是有效的 JSON", "は通常の JSON として読めません", "일반 JSON이 아님", "อ่านเป็น JSON ไม่ได้", "no es JSON válido", "não é JSON válido", "ist kein gültiges JSON", "не обычный JSON", "n'est pas du JSON valide"]),
    ("late", ["逾期", "期限切れ", "지연", "เลยกำหนด", "tarde", "atrasado", "spät", "просрочено", "en retard"]),
    ("left", ["剩余", "残り", "남음", "เหลือ", "rest.", "rest.", "übrig", "ост.", "rest."]),
    ("min", ["分钟", "分", "분", "นาที", "min", "min", "Min.", "мин", "min"]),
    ("next at", ["下次", "次回", "다음", "เตือนเวลา", "sig. a las", "próx. às", "nächstes", "след. в", "suiv. à"]),
    ("notifications", ["条通知", "件の通知", "개의 알림", "การแจ้งเตือน", "notificaciones", "notificações", "Meldungen", "уведомл.", "notifications"]),
    ("of", ["/", "/", "/", "จาก", "de", "de", "von", "из", "sur"]),
    ("off", ["关闭", "オフ", "꺼짐", "ปิด", "off", "off", "aus", "выкл.", "off"]),
    ("old", ["旧", "旧", "이전", "เก่า", "ant.", "ant.", "alt", "стар.", "anc."]),
    ("on", ["开启", "オン", "켜짐", "เปิด", "on", "on", "an", "вкл.", "on"]),
    ("primary", ["主", "メイン", "주", "หลัก", "principal", "principal", "primär", "осн.", "principal"]),
    ("reminder in {0} min", ["{0} 分钟后提醒", "{0}分後に通知", "{0}분 후 알림", "เตือนในอีก {0} นาที", "aviso en {0} min", "aviso em {0} min", "Erinnerung in {0} Min.", "напомн. через {0} мин", "rappel dans {0} min"]),
    ("sitting", ["已坐", "着席中", "앉은 시간", "นั่งมาแล้ว", "sentado", "sentado", "sitzend", "сидя", "assis"]),
    ("starts", ["开始于", "開始", "시작", "เริ่ม", "inicia", "inicia", "startet", "старт", "débute"]),
    ("{0} (leap)", ["闰{0}", "閏{0}", "윤{0}", "{0} (อธิกมาส)", "{0} (bisiesto)", "{0} (bissexto)", "{0} (Schaltm.)", "{0} (високосн.)", "{0} (bissext.)"]),
    ("{0} Bluetooth devices", ["{0} 个蓝牙设备", "Bluetoothデバイス {0}台", "Bluetooth 기기 {0}개", "อุปกรณ์ Bluetooth {0} เครื่อง", "{0} dispositivos Bluetooth", "{0} dispositivos Bluetooth", "{0} Bluetooth-Geräte", "Bluetooth-устройств: {0}", "{0} appareils Bluetooth"]),
    ("{0} d", ["{0} 天", "{0}日", "{0}일", "{0} วัน", "{0} d", "{0} d", "{0} T.", "{0} д", "{0} j"]),
    ("{0} day late", ["逾期 {0} 天", "{0}日遅れ", "{0}일 지남", "เลย {0} วัน", "{0} día tarde", "{0} dia atrasado", "{0} Tag spät", "{0} дн. просроч.", "{0} j retard"]),
    ("{0} day left", ["还剩 {0} 天", "あと{0}日", "{0}일 남음", "เหลือ {0} วัน", "Queda {0} día", "Falta {0} dia", "Noch {0} Tag", "Ост. {0} дн.", "{0} j restant"]),
    ("{0} days", ["{0} 天", "{0}日", "{0}일", "{0} วัน", "{0} días", "{0} dias", "{0} Tage", "{0} дн.", "{0} jours"]),
    ("{0} days late", ["逾期 {0} 天", "{0}日遅れ", "{0}일 지남", "เลย {0} วัน", "{0} días tarde", "{0} dias atrasado", "{0} Tage spät", "{0} дн. просроч.", "{0} j retard"]),
    ("{0} days left", ["还剩 {0} 天", "あと{0}日", "{0}일 남음", "เหลือ {0} วัน", "Quedan {0} días", "Faltam {0} dias", "Noch {0} Tage", "Ост. {0} дн.", "{0} j restants"]),
    ("{0} files", ["{0} 个文件", "{0}件のファイル", "파일 {0}개", "{0} ไฟล์", "{0} archivos", "{0} arquivos", "{0} Dateien", "{0} файлов", "{0} fichiers"]),
    ("{0} h", ["{0} 小时", "{0}時間", "{0}시간", "{0} ชม.", "{0} h", "{0} h", "{0} Std.", "{0} ч", "{0} h"]),
    ("{0} h {1} min left", ["还剩 {0} 小时 {1} 分钟", "残り{0}時間{1}分", "{0}시간 {1}분 남음", "เหลือ {0} ชม. {1} นาที", "{0} h {1} min rest.", "{0} h {1} min rest.", "Noch {0} Std. {1} Min.", "Ост. {0} ч {1} мин", "{0} h {1} min rest."]),
    ("{0} item", ["{0} 项", "{0}件", "{0}개", "{0} รายการ", "{0} elemento", "{0} item", "{0} Element", "{0} эл.", "{0} élément"]),
    ("{0} items", ["{0} 项", "{0}件", "{0}개", "{0} รายการ", "{0} elementos", "{0} itens", "{0} Elemente", "{0} эл.", "{0} éléments"]),
    ("{0} leap", ["闰{0}", "閏{0}", "윤{0}", "{0} อธิก", "{0} bis.", "{0} bis.", "{0} Sch.", "{0} вис.", "{0} bis."]),
    ("{0} min", ["{0} 分钟", "{0}分", "{0}분", "{0} นาที", "{0} min", "{0} min", "{0} Min.", "{0} мин", "{0} min"]),
    ("{0} min left", ["还剩 {0} 分钟", "残り{0}分", "{0}분 남음", "เหลือ {0} นาที", "{0} min rest.", "{0} min rest.", "Noch {0} Min.", "Ост. {0} мин", "{0} min rest."]),
    ("{0} min of daylight left", ["距日落 {0} 分钟", "日没まで{0}分", "일몰까지 {0}분", "เหลือแสงแดด {0} นาที", "{0} min de luz", "{0} min de luz", "{0} Min. Tageslicht", "Света: {0} мин", "{0} min de jour"]),
    ("{0} min of focus done", ["已专注 {0} 分钟", "{0}分間の集中が終了", "{0}분 집중 완료", "โฟกัสครบ {0} นาทีแล้ว", "{0} min de enfoque", "{0} min de foco", "{0} Min. Fokus fertig", "{0} мин фокуса", "{0} min de focus"]),
    ("{0} of daylight left", ["距日落 {0}", "日没まで {0}", "일몰까지 {0}", "เหลือแสงแดด {0}", "{0} de luz", "{0} de luz", "{0} Tageslicht", "Света: {0}", "{0} de jour"]),
    ("{0} of {1}", ["{0} / {1}", "{0} / {1}", "{0} / {1}", "{0} จาก {1}", "{0} de {1}", "{0} de {1}", "{0} von {1}", "{0} из {1}", "{0} sur {1}"]),
    ("{0} task today", ["今天 {0} 个任务", "今日のタスク {0}件", "오늘 할 일 {0}개", "วันนี้ {0} งาน", "{0} tarea hoy", "{0} tarefa hoje", "{0} Aufgabe heute", "{0} задача сегодня", "{0} tâche aujourd'hui"]),
    ("{0} tasks to do", ["{0} 个待办任务", "やること {0}件", "할 일 {0}개", "{0} งานที่ต้องทำ", "{0} tareas pendientes", "{0} tarefas pendentes", "{0} offene Aufgaben", "Задач: {0}", "{0} tâches à faire"]),
    ("{0} tasks today", ["今天 {0} 个任务", "今日のタスク {0}件", "오늘 할 일 {0}개", "วันนี้ {0} งาน", "{0} tareas hoy", "{0} tarefas hoje", "{0} Aufgaben heute", "Сегодня задач: {0}", "{0} tâches aujourd'hui"]),
    ("{0} upcoming", ["{0} 个即将到来", "今後 {0}件", "예정 {0}개", "{0} รายการถัดไป", "{0} próximas", "{0} próximas", "{0} bald fällig", "Скоро: {0}", "{0} à venir"]),
    ("{0} {1}/{2}", ["{2}/{1} 周{0}", "{2}/{1} ({0})", "{2}/{1} ({0})", "{0} {1}/{2}", "{0} {1}/{2}", "{0} {1}/{2}", "{0} {1}/{2}", "{0} {1}/{2}", "{0} {1}/{2}"]),
    ("{0}, {1}", ["{1} 周{0}", "{1} ({0})", "{1} ({0})", "{0} {1}", "{0}, {1}", "{0}, {1}", "{0}, {1}", "{0}, {1}", "{0}, {1}"]),
    ("{0}/{1}", ["{1}/{0}", "{1}/{0}", "{1}/{0}", "{0}/{1}", "{0}/{1}", "{0}/{1}", "{0}/{1}", "{0}/{1}", "{0}/{1}"]),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::path::Path;

    fn sources(dir: &Path, out: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                sources(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push((path.file_name().unwrap().to_string_lossy().into_owned(), std::fs::read_to_string(&path).unwrap()));
            }
        }
    }

    fn literals(mut code: &str) -> Vec<String> {
        let mut out = Vec::new();
        while let Some(body) = code.trim_start().strip_prefix('"') {
            let mut text = String::new();
            let mut chars = body.char_indices();
            let mut end = body.len();
            while let Some((i, c)) = chars.next() {
                match c {
                    '"' => { end = i + 1; break; }
                    '\\' => text.extend(chars.next().map(|(_, c)| c)),
                    c => text.push(c),
                }
            }
            out.push(text);
            let Some(rest) = body[end..].trim_start().strip_prefix(',') else { break };
            code = rest;
        }
        out
    }

    fn pairs_in_the_code() -> BTreeSet<(String, String)> {
        let mut files = Vec::new();
        sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
        let mut pairs = BTreeSet::new();
        for (name, code) in &files {
            for call in ["tr(", "labeled(", "with_detail(", "note("] {
                if call == "note(" && name != "settings_win.rs" {
                    continue;
                }
                for (at, _) in code.match_indices(call) {
                    if code[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                        continue;
                    }
                    for pair in literals(&code[at + call.len()..]).chunks_exact(2) {
                        pairs.insert((pair[0].clone(), pair[1].clone()));
                    }
                }
            }
        }
        pairs
    }

    fn slots(text: &str) -> Vec<&str> {
        let mut found: Vec<&str> = text.split('{').skip(1).filter_map(|p| p.split_once('}').map(|(n, _)| n)).collect();
        found.sort();
        found
    }

    #[test]
    fn the_table_is_sorted_and_keeps_every_slot() {
        assert!(WORDS.windows(2).all(|w| w[0].0 < w[1].0), "binary search needs sorted keys without repeats");
        for (en, words) in WORDS {
            for word in words {
                assert!(!word.is_empty(), "{en} has an empty translation");
                assert_eq!(slots(word), slots(en), "{en} -> {word}");
            }
        }
    }

    #[test]
    fn every_text_in_the_code_is_translated_and_no_row_is_left_over() {
        let pairs = pairs_in_the_code();
        assert!(pairs.len() > 300, "the scan reads the code");
        for (vi, en) in &pairs {
            assert_eq!(slots(vi), slots(en), "{vi} / {en}");
        }
        let used: BTreeSet<&str> = pairs.into_iter().map(|(vi, en)| key(&vi, en.leak())).collect();
        let known: BTreeSet<&str> = WORDS.iter().map(|w| w.0).collect();
        assert_eq!(used.difference(&known).collect::<Vec<_>>(), Vec::<&&str>::new(), "not translated");
        assert_eq!(known.difference(&used).collect::<Vec<_>>(), Vec::<&&str>::new(), "no longer used");
    }

    #[test]
    fn clear_weather_and_the_clear_button_are_two_words() {
        assert_eq!(find("Trời quang", "Clear", Lang::Ja), Some("快晴"));
        assert_eq!(find("Xóa", "Clear", Lang::Ja), Some("クリア"));
        assert_eq!(find("Nhạc", "Music", Lang::Vi), None);
    }
}
