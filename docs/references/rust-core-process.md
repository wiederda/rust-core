# rust-core-process

Starten, Überwachen, Erfassen und Beenden externer Prozesse sowie
Prozessinformationen und Argumentprüfung.

- Crate: `rust-core-process` (Bibliotheksname `rust_core_process`)
- Abhängigkeiten: `rust-core-error`, `sysinfo`, `wait-timeout`, `tempfile`
- Plattform: Windows und Linux (plattformabhängige Implementierungen)

## Einbindung

```toml
[dependencies]
rust-core-process = { git = "https://github.com/wiederda/rust-core", package = "rust-core-process" }
```

## Öffentliche API

### Top-Level

| Element | Signatur | Verhalten |
|---|---|---|
| `ProcessOutput` | `pub struct ProcessOutput { pub stdout: String, pub stderr: String, pub exit_code: Option<i32>, pub success: bool }` | Erfasste Prozessausgabe (`Debug`, `Clone`, `PartialEq`, `Eq`); `exit_code` ist `None`, wenn kein Exit-Code verfügbar ist (z. B. signalbasiertes Ende) |
| `execute_simple_command` | `pub fn execute_simple_command(name: &str, args: &[&str]) -> Result<ProcessOutput>` | Führt den Befehl aus und erfasst die Ausgabe (Delegation an `output::execute_and_capture`) |

### `mod execution`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `start_process` | `pub fn start_process(name: &str, args: &[&str]) -> Result<std::process::Child>` | Validiert Argumente und startet den Prozess über `Command::new(name).args(args).spawn()`; gibt das Kind-Handle zurück |
| `start_process_with_timeout` | `pub fn start_process_with_timeout(name: &str, args: &[&str], timeout_secs: u64) -> Result<ProcessOutput>` | Delegiert an `timeouts::execute_with_timeout` |
| `configure_hidden_console` | `pub fn configure_hidden_console(command: &mut Command)` | Setzt unter Windows das Flag `CREATE_NO_WINDOW` (`0x0800_0000`), damit kein Konsolenfenster erscheint; auf anderen Plattformen wirkungslos |

### `mod arguments`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `validate_args` | `pub fn validate_args(args: &[&str]) -> Result<()>` | Liefert `CoreError::Validation`, wenn ein Argument ein Nullbyte (`\0`) enthält |
| `escape_arg` | `pub fn escape_arg(arg: &str) -> String` | Quotet ein Argument für eine POSIX-Shell (`'` → `'\''`); für Prozessstarts sollte `Command::args` bevorzugt werden |

### `mod output`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `execute_and_capture` | `pub fn execute_and_capture(name: &str, args: &[&str]) -> Result<ProcessOutput>` | Führt den Prozess aus, erfasst stdout/stderr, wandelt verlustbehaftet in UTF-8 um und liefert Exit-Code/Erfolg |
| `execute_and_capture_hidden` | `pub fn execute_and_capture_hidden(name: &str, args: &[&str]) -> Result<ProcessOutput>` | Wie oben, unter Windows ohne sichtbares Konsolenfenster (für GUI-Anwendungen mit Konsolenprogrammen wie FFmpeg) |
| `ProcessOutput` | Re-Export von `super::ProcessOutput` | — |

`output` ist der bevorzugte Weg für `execute_simple_command`.

### `mod exit_codes`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `is_success` | `pub fn is_success(code: i32) -> bool` | `code == 0` |
| `is_error` | `pub fn is_error(code: i32) -> bool` | `code != 0` |
| `exit_code_text` | `pub fn exit_code_text(code: i32) -> &'static str` | Textzuordnung: `0` Erfolg, `1` Allgemeiner Fehler, `2` Verwendung falsch, `126` Kann nicht ausgeführt werden, `127` Befehl nicht gefunden, `128` Prozess durch Signal beendet, `130` Durch SIGINT beendet, `143` Durch SIGTERM beendet, sonst `Unbekannter Exit-Code` |

### `mod timeouts`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `execute_with_timeout` | `pub fn execute_with_timeout(name: &str, args: &[&str], timeout_secs: u64) -> Result<ProcessOutput>` | Startet den Prozess mit stdout/stderr in temporären Dateien (vermeidet volle Pipe-Puffer), wartet höchstens `timeout_secs`. Bei Überschreitung wird der Prozess beendet (`kill` + `wait`) und `CoreError::Process` mit `"Zeitüberschreitung nach N Sekunden: name"` geliefert. |

### `mod termination`

| Funktion | Signatur | Plattformverhalten |
|---|---|---|
| `terminate_process` | `pub fn terminate_process(pid: u32) -> Result<()>` | Windows: `taskkill /PID <pid> /T`; Linux: `kill -TERM <pid>` |
| `kill_process` | `pub fn kill_process(pid: u32) -> Result<()>` | Windows: `taskkill /PID <pid> /T /F`; Linux: `kill -KILL <pid>` |

- `pid == 0` wird als `CoreError::Validation` abgelehnt.
- Andere Plattformen als Windows/Linux liefern `CoreError::Process`.
- Fehler des Beendigungsbefehls werden mit dessen stderr als `CoreError::Process` gemeldet.

### `mod info`

```rust
pub struct ProcessInfo {
    pub pid: u32,
    pub parent_pid: Option<u32>,
    pub command: String,
    pub status: String,
    pub start_time: std::time::SystemTime,
}
```

`get_process_info(pid: u32) -> Result<ProcessInfo>` aktualisiert die
Informationen per `sysinfo`. `command` ist die Kommandozeile mit Leerzeichen
verbunden oder der Prozessname, wenn keine Argumente vorliegen; `status` ist die
Debug-Darstellung des `sysinfo`-Prozessstatus; `start_time` ist
`UNIX_EPOCH + start_time`-Sekunden. Nicht gefundene oder nicht zugängliche
Prozesse liefern `CoreError::Process`.

## Beispiel

```rust
use rust_core_process::{arguments, output, exit_codes, ProcessOutput};

assert!(arguments::validate_args(&["ok"]).is_ok());
assert!(arguments::validate_args(&["bad\0arg"]).is_err());
assert_eq!(arguments::escape_arg("a'b"), "'a'\\''b'");

let result: ProcessOutput = output::execute_and_capture("git", &["--version"])?;
if result.success {
    println!("{}", result.stdout.trim());
}
assert!(exit_codes::is_success(0));
assert_eq!(exit_codes::exit_code_text(127), "Befehl nicht gefunden");
# Ok::<(), rust_core_error::CoreError>(())
```

Timeout-Variante:

```rust
use rust_core_process::timeouts;

// Bricht nach 10 Sekunden ab und beendet den Prozess.
let output = timeouts::execute_with_timeout("ping", &["-n", "100", "127.0.0.1"], 10);
```

## Hinweise und Grenzen

- Argumente werden direkt über `Command::args` übergeben, nie über eine Shell
  zusammengesetzt.
- Ausgaben werden verlustbehaftet als UTF-8 dekodiert.
- `execute_with_timeout` puffert die Ausgabe in temporären Dateien; der Prozess
  selbst läuft ohne eigenes Timeout-Handle weiter, bis `wait_timeout` abläuft.
- Beenden nutzt Betriebssystembefehle (`taskkill`, `kill`) und wirkt auf den
  angegebenen PID; unter Windows wird mit `/T` auch der Prozessbaum beendet.
- `configure_hidden_console` betrifft nur Windows.

## Tests

Unit-Tests prüfen Nullbyte-Validierung und Shell-Quoting
(`cargo test -p rust-core-process`).
