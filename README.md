# BMI Rechner

Ein einfacher Body-Mass-Index (BMI) Rechner in Rust.

## Beschreibung

Dieses Programm berechnet den Body-Mass-Index (BMI) basierend auf der Eingabe von Gewicht und Körpergröße.

## Funktionen

- Berechnung des BMI basierend auf Gewicht (kg) und Größe (cm)
- Validierung der Eingabewerte (Gewicht: 40–500 kg, Größe: 100–300 cm)
- Kategorisierung des BMI-Werts nach denselben Grenzen wie die ursprüngliche Java-Version
- Fehlerbehandlung für ungültige Eingaben
- Nach einer Berechnung: neue Berechnung starten oder Programm beenden

## Verwendung

```bash
cargo run
```

Ungültige Eingaben werden abgelehnt und das aktuelle Feld wird erneut abgefragt.

Nach jeder Berechnung kann eine neue Berechnung gestartet oder das Programm beendet werden.

## Anforderungen

- Rust 1.85+ (Cargo)
