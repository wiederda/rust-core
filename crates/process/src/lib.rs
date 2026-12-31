//! Starten, Überwachen und Beenden externer Prozesse.

use std::process::{Command, Stdio};
use std::time::Duration;

use rust_core_error::{CoreError, Result};

/// Erfasste Prozessausgabe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessOutput {
    pub stdout: String,
    pub stderr: String,
    /// Bei signalbasiertem Prozessende kann kein Exit-Code verfügbar sein.
    pub exit_code: Option<i32>,
    pub success: bool,
}

/// Externe Programme starten.
pub mod execution {
    use super::*;

    pub fn start_process(name: &str, args: &[&str]) -> Result<std::process::Child> {
        arguments::validate_args(args)?;
        Command::new(name).args(args).spawn().map_err(|e| {
            CoreError::Process(format!("Prozess '{name}' kann nicht gestartet werden: {e}"))
        })
    }

    /// Startet einen Prozess und wartet höchstens `timeout_secs` Sekunden.
    /// Der Prozess wird bei Überschreitung beendet.
    pub fn start_process_with_timeout(
        name: &str,
        args: &[&str],
        timeout_secs: u64,
    ) -> Result<ProcessOutput> {
        timeouts::execute_with_timeout(name, args, timeout_secs)
    }

    /// Verhindert, dass ein gestarteter Prozess unter Windows ein
    /// Konsolenfenster öffnet. Auf anderen Plattformen hat der Aufruf keine
    /// Auswirkung.
    pub fn configure_hidden_console(command: &mut Command) {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        #[cfg(not(windows))]
        {
            let _ = command;
        }
    }
}

/// Argumentprüfung und Shell-Darstellung.
pub mod arguments {
    use super::*;

    pub fn validate_args(args: &[&str]) -> Result<()> {
        if args.iter().any(|arg| arg.contains('\0')) {
            return Err(CoreError::Validation(
                "Prozessargument enthält ein Nullbyte".to_owned(),
            ));
        }
        Ok(())
    }

    /// Quotet ein Argument für eine POSIX-Shell. Für Prozessstarts sollte
    /// vorzugsweise `Command::args` statt einer Shell verwendet werden.
    pub fn escape_arg(arg: &str) -> String {
        format!("'{}'", arg.replace('\'', "'\\''"))
    }
}

/// Standardausgabe und Fehlerausgabe erfassen.
pub mod output {
    pub use super::ProcessOutput;
    use super::{Command, CoreError, Result, arguments};

    pub fn execute_and_capture(name: &str, args: &[&str]) -> Result<ProcessOutput> {
        execute_capture(name, args, false)
    }

    /// Wie [`execute_and_capture`], unter Windows jedoch ohne sichtbares Konsolenfenster.
    ///
    /// Für GUI-Anwendungen geeignet, die FFmpeg/ffprobe oder ähnliche
    /// Konsolenprogramme im Hintergrund ausführen.
    pub fn execute_and_capture_hidden(name: &str, args: &[&str]) -> Result<ProcessOutput> {
        execute_capture(name, args, true)
    }

    fn execute_capture(name: &str, args: &[&str], hidden: bool) -> Result<ProcessOutput> {
        arguments::validate_args(args)?;
        let mut command = Command::new(name);
        command.args(args);
        if hidden {
            super::execution::configure_hidden_console(&mut command);
        }
        let output = command.output().map_err(|e| {
            CoreError::Process(format!(
                "Programm '{name}' kann nicht ausgeführt werden: {e}"
            ))
        })?;
        Ok(ProcessOutput {
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            exit_code: output.status.code(),
            success: output.status.success(),
        })
    }
}

/// Exit-Codes auswerten.
pub mod exit_codes {
    pub fn is_success(code: i32) -> bool {
        code == 0
    }
    pub fn is_error(code: i32) -> bool {
        code != 0
    }

    pub fn exit_code_text(code: i32) -> &'static str {
        match code {
            0 => "Erfolg",
            1 => "Allgemeiner Fehler",
            2 => "Verwendung falsch",
            126 => "Kann nicht ausgeführt werden",
            127 => "Befehl nicht gefunden",
            128 => "Prozess durch Signal beendet",
            130 => "Durch SIGINT beendet",
            143 => "Durch SIGTERM beendet",
            _ => "Unbekannter Exit-Code",
        }
    }
}

/// Prozessausführung mit Zeitbegrenzung.
pub mod timeouts {
    use super::*;
    use std::io::{Read, Seek, SeekFrom};
    use wait_timeout::ChildExt;

    pub fn execute_with_timeout(
        name: &str,
        args: &[&str],
        timeout_secs: u64,
    ) -> Result<ProcessOutput> {
        arguments::validate_args(args)?;
        let mut stdout_file = tempfile::NamedTempFile::new().map_err(|e| {
            CoreError::Process(format!(
                "Temporäre stdout-Datei kann nicht erstellt werden: {e}"
            ))
        })?;
        let mut stderr_file = tempfile::NamedTempFile::new().map_err(|e| {
            CoreError::Process(format!(
                "Temporäre stderr-Datei kann nicht erstellt werden: {e}"
            ))
        })?;

        let stdout_handle = stdout_file.reopen().map_err(|e| {
            CoreError::Process(format!("stdout-Datei kann nicht geöffnet werden: {e}"))
        })?;
        let stderr_handle = stderr_file.reopen().map_err(|e| {
            CoreError::Process(format!("stderr-Datei kann nicht geöffnet werden: {e}"))
        })?;
        let mut child = Command::new(name)
            .args(args)
            .stdout(Stdio::from(stdout_handle))
            .stderr(Stdio::from(stderr_handle))
            .spawn()
            .map_err(|e| {
                CoreError::Process(format!(
                    "Programm '{name}' kann nicht gestartet werden: {e}"
                ))
            })?;

        let status = match child
            .wait_timeout(Duration::from_secs(timeout_secs))
            .map_err(|e| {
                CoreError::Process(format!("Auf Prozess kann nicht gewartet werden: {e}"))
            })? {
            Some(status) => status,
            None => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(CoreError::Process(format!(
                    "Zeitüberschreitung nach {timeout_secs} Sekunden: {name}"
                )));
            }
        };

        stdout_file
            .as_file_mut()
            .seek(SeekFrom::Start(0))
            .map_err(|e| {
                CoreError::Process(format!("stdout-Datei kann nicht positioniert werden: {e}"))
            })?;
        stderr_file
            .as_file_mut()
            .seek(SeekFrom::Start(0))
            .map_err(|e| {
                CoreError::Process(format!("stderr-Datei kann nicht positioniert werden: {e}"))
            })?;
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        stdout_file
            .read_to_end(&mut stdout)
            .map_err(|e| CoreError::Process(format!("stdout kann nicht gelesen werden: {e}")))?;
        stderr_file
            .read_to_end(&mut stderr)
            .map_err(|e| CoreError::Process(format!("stderr kann nicht gelesen werden: {e}")))?;

        Ok(ProcessOutput {
            stdout: String::from_utf8_lossy(&stdout).into_owned(),
            stderr: String::from_utf8_lossy(&stderr).into_owned(),
            exit_code: status.code(),
            success: status.success(),
        })
    }
}

/// Prozesse beenden.
pub mod termination {
    use super::*;

    fn run_termination(pid: u32, force: bool) -> Result<()> {
        if pid == 0 {
            return Err(CoreError::Validation(
                "PID 0 ist keine zulässige Prozesskennung".to_owned(),
            ));
        }
        #[cfg(windows)]
        let output = {
            let pid_arg = pid.to_string();
            let mut command = Command::new("taskkill");
            command.args(["/PID", pid_arg.as_str(), "/T"]);
            if force {
                command.arg("/F");
            }
            command.output()
        };
        #[cfg(target_os = "linux")]
        let output = {
            let pid_arg = pid.to_string();
            Command::new("kill")
                .args([if force { "-KILL" } else { "-TERM" }, pid_arg.as_str()])
                .output()
        };
        #[cfg(not(any(windows, target_os = "linux")))]
        let output: std::io::Result<std::process::Output> = Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "Prozessbeendigung auf dieser Plattform nicht implementiert",
        ));

        let output = output.map_err(|e| {
            CoreError::Process(format!(
                "Beendigungsbefehl konnte nicht ausgeführt werden: {e}"
            ))
        })?;
        if output.status.success() {
            Ok(())
        } else {
            Err(CoreError::Process(format!(
                "Prozess {pid} konnte nicht beendet werden: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )))
        }
    }

    pub fn terminate_process(pid: u32) -> Result<()> {
        run_termination(pid, false)
    }
    pub fn kill_process(pid: u32) -> Result<()> {
        run_termination(pid, true)
    }
}

/// Informationen zu einem laufenden Prozess.
pub mod info {
    use super::*;
    use std::time::{Duration as StdDuration, UNIX_EPOCH};
    use sysinfo::{Pid, ProcessesToUpdate, System};

    #[derive(Debug, Clone)]
    pub struct ProcessInfo {
        pub pid: u32,
        pub parent_pid: Option<u32>,
        pub command: String,
        pub status: String,
        pub start_time: std::time::SystemTime,
    }

    pub fn get_process_info(pid: u32) -> Result<ProcessInfo> {
        let mut system = System::new();
        let process_id = Pid::from_u32(pid);
        system.refresh_processes(ProcessesToUpdate::Some(&[process_id]), true);
        let process = system.process(process_id).ok_or_else(|| {
            CoreError::Process(format!(
                "Prozess {pid} wurde nicht gefunden oder ist nicht zugänglich"
            ))
        })?;
        let command = if process.cmd().is_empty() {
            process.name().to_string_lossy().into_owned()
        } else {
            process
                .cmd()
                .iter()
                .map(|part| part.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join(" ")
        };
        Ok(ProcessInfo {
            pid,
            parent_pid: process.parent().map(|parent| parent.as_u32()),
            command,
            status: format!("{:?}", process.status()),
            start_time: UNIX_EPOCH + StdDuration::from_secs(process.start_time()),
        })
    }
}

/// Führt einen Befehl aus und erfasst seine Ausgabe.
pub fn execute_simple_command(name: &str, args: &[&str]) -> Result<ProcessOutput> {
    output::execute_and_capture(name, args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_null_bytes() {
        assert!(arguments::validate_args(&["ok"]).is_ok());
        assert!(arguments::validate_args(&["bad\0arg"]).is_err());
    }

    #[test]
    fn shell_quotes_single_quotes() {
        assert_eq!(arguments::escape_arg("a'b"), "'a'\\''b'");
    }
}
