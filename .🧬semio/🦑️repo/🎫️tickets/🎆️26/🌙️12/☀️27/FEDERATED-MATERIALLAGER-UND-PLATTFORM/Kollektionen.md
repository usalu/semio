# Kollektionen im Entwurfsablauf

Kollektionen erhalten beim Anlegen eine dauerhafte Kennung. Entwerfende können Bauteile hinzufügen oder entfernen, eine Kollektion umbenennen, archivieren und wiederherstellen. Diese Änderungen sind revisionsgebunden. Ein Entwurf aus der Kollektion erhält deren Titel als Vorschlag und verwendet die Bauteile in der gespeicherten Reihenfolge. Fehlende Katalogpositionen bleiben in der Kollektion sichtbar.

Die Interessentenzählung ermittelt je Bauteil die Zahl anderer Profile mit einer aktiven Vormerkung. Mehrere Kollektionen desselben Profils erhöhen diese Zahl einmal. Ein archivierter Eintrag kann wiederhergestellt werden. Andere Profile erhalten weder die Namen noch die Inhalte fremder Kollektionen.

## Abnahme

- `tests/kollektionen.mjs` prüft Identität, Umbenennen, Mitgliedschaft, Revisionen, Archivierung, Wiederherstellung, Zugriff und Neustart. Eine SQL-Abfrage bildet die Interessentenzahl aus dem Ereignisprotokoll nach.
- `tests/browser.mjs` startet beim Vormerken in der Entdecken-Ansicht und prüft das Umbenennen, Archivieren und Wiederherstellen bis zur Übernahme in einen benannten Vorentwurf.

Der Browsertest und der eigenständige Build waren erfolgreich. Der Kollektions- und Neustarttest bestand gegen den Quellstand und das Paket. Der Vergleich mit dem vorhandenen Demo-Ereignisprotokoll bestätigte die bestehenden Kollektionen und Interessentenzahlen. Die Bauteilreferenz blieb bei zurückgezogenem Angebot erhalten und konnte anschließend entfernt werden. Die Live-Abnahme überprüfte die Interessentenzahl aus den aktiven Kollektionen der drei Demo-Profile und bestätigte alle sechs Vorentwürfe.
