# Bedarfstermine und Lagerverfügbarkeit

Ein gespeicherter Vorentwurf kann einen Bedarfstermin tragen. Bei der projektbezogenen Buchung wird ein Abholtermin vorgeschlagen und gegen die Vorentwurfsrevision, den Bedarfstermin und das geplante Lagerzeitfenster geprüft. Ein Lager kann das Fenster ändern und sieht, welche bestätigten Buchungen dadurch abweichen. Entwerfende sehen den Konflikt in ihrer Reservierungsliste. Eine Terminverschiebung gibt reservierte Stücke nicht frei.

Suche, Entwurf und Lager verwenden dieselben inklusiven Grenzen und ISO-Kalendertage. Eine undatierte Buchung ohne Bedarfstermin bleibt eine Mengenbindung. Ein gelistetes, noch verbautes Bauteil ohne bestätigtes Startdatum kann keinen bestimmten Abholtermin erhalten. Die Angaben sind Planungswerte.

Kalender und Grenztage wurden mit SQLite verglichen. Die Föderationsprüfung deckt ungültige Daten, Abholung vor dem Fenster oder nach dem Entwurfsbedarf und einen Konflikt nach Änderung des Lagerzeitfensters ab. Chromium und das [eigenständige macOS-Paket](/Users/ueli/.mit-bestand/releases/2026-12-28-termine) haben den Weg vom Bedarfstermin bis zur datierten Buchung geprüft. Öffentliches Hosting bleibt offen. Der DNS-Name entwerfen.mit-bestand.de lieferte weiterhin ENODATA.

Der Stand läuft in der lokalen Demo mit den bestehenden Datenbanken. Die Live-Abnahme hat die Plattform, alle drei Lager, die Stückliste, das Lagerformular und die Geometrie bestätigt.
