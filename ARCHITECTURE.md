# Architektur des rust-core Workspaces

## Abhängigkeitsregeln

```text
                    rust-core-error
                    (Fehlerbasis)
                     /    |     \\
                    /     |      \\
               rust-core  |   Feature-Crates
                    |     |   (filesystem, process,
                    |     |    platform, security,
                    |     |    network, gui, xlsx)
                    |     |
              config / logging
```

Die verbindlichen Regeln lauten:

1. `rust-core-error` hängt von keinem anderen Workspace-Crate ab.
2. `rust-core` darf `rust-core-error` verwenden, aber keine Feature-Crates.
3. Feature-Crates dürfen `rust-core-error` und bei Bedarf `rust-core` verwenden.
4. `config` und `logging` dürfen gemeinsame Basistypen aus `rust-core` verwenden.
5. Zwischen Feature-Crates gibt es keine gegenseitigen Abhängigkeiten.
6. GUI-Funktionalität bleibt in `rust-core-gui`; CLI-Anwendungen müssen dieses Crate nicht einbinden.

## Grundprinzipien

- Ein Fehler darf nicht als Erfolg zurückgegeben werden.
- Funktionen müssen echte Daten oder echte Betriebssystemergebnisse liefern; keine konstanten Platzhalterwerte.
- Plattformabhängiger Code wird mit `cfg` isoliert.
- Prozessargumente werden direkt über `Command::args` übergeben, nicht über eine Shell zusammengesetzt.
- Dateioperationen sollen temporäre Dateien und Fehlerbehandlung verwenden, wo dies sinnvoll ist.
- Sicherheitsfunktionen dokumentieren ihre Grenzen. Insbesondere ist Date überschreiben keine sichere physische Löschgarantie.
- Netzwerkfunktionen verwenden einen etablierten HTTP-Client statt eigener HTTP-Protokollimplementierung.

## Stabilität

Der Core ist derzeit noch nicht in Anwendungen eingebunden. Paketnamen, öffentliche APIs und interne Struktur können in dieser Phase bereinigt werden. Vor dem ersten produktiven Einsatz sollen die Workspace-Checks und Tests auf Windows und Linux erfolgreich sein. Danach werden öffentliche Schnittstellen grundsätzlich additiv weiterentwickelt; inkompatible Änderungen benötigen eine bewusste Versionsentscheidung.
