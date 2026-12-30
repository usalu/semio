# Produktionsreife von Materiallager und Plattform

## Föderation bei Verbindungsverlust

Die Plattform schreibt Reservierungen, Freigaben und Nachrichten in ihr Ereignisprotokoll, bevor sie sie an ein Lager übermittelt. Ein verlorener Empfangsbeleg lässt den Auftrag offen. Der Dienst versucht die ursprüngliche Anfrage anhand derselben Kennung erneut, auch nach einem Neustart. Das Lager verarbeitet jede Anfrage je Föderationspartner und Akteur einmal. Die Plattform zeigt bestätigte Aufträge und die Anzahl ausstehender Bestätigungen. Eine fachliche Ablehnung bleibt für dieselbe Anfrage reproduzierbar. Offene Reservierungen für die Stückliste halten die betroffene Entwurfsrevision fest.

Die Föderationsprojektion speichert pro Lager den letzten bestätigten Katalog samt Abrufzeit in SQLite. Bei Verbindungsverlust zeigt die Plattform den Stand als offline an. Nach einem Neustart bindet sie den gespeicherten Stand nur an dieselbe Lagerkennung und dieselbe Dienst-URL. Die aktuelle Verfügbarkeit entscheidet weiterhin das Lager bei der Buchung.

`tests/dispatch.mjs` verwendet ein echtes Lager, einen Proxy, der nach dem Lager-Commit die Antwort verwirft, und einen Neustart der Plattform mit derselben SQLite-Datei. Geprüft sind die einmalige Bestandsbelastung, die Wiederherstellung der Buchung, dieselbe Ablehnung beim erneuten Senden und das Lesen des letzten Katalogs, wenn beim Neustart kein Lager erreichbar ist. Der Test zählt bestätigte Buchungen zusätzlich direkt mit einer SQL-Abfrage.

## Demos und Abnahme

- [Materiallager](http://127.0.0.1:4381/) · Berlin Westhafen. Der lokale Team-Zugangsschlüssel liegt in `~/.mit-bestand/studio/L0.key`.
- [Plattform](http://127.0.0.1:4380/) · Föderierter Katalog und Vorentwürfe.

Die Wiederherstellungsprüfung und der Föderationstest sind bestanden. Ein Rückgabetest prüft auch den verlorenen Beleg einer Freigabe. Die Standortprojektion des Lagers lässt die gespeicherten Standortereignisse unverändert. Der Regressionstest gleicht drei erneute Projektionen derselben Standortfolge mit einer SQLite-Abfrage ab.

Der Paketbau verwendet die aktuelle Semio-Viewport-Funktion für Breite und Höhe. Das Frontend bündelt React und React DOM jeweils aus einer Auflösung, damit auch importierte Semio-Komponenten dieselbe React-Instanz verwenden. Browser-, Föderations- und Pakettests bestanden. Beide Demos wurden umgestellt und auf ihren vier Ports erneut im Browser geprüft.

Vor der Umstellung hat `sicherungsprobe.mjs` die vier laufenden Demo-Datenbanken online kopiert und jede Kopie per SQLite-Integritätsprüfung geöffnet. Die Prüfung umfasst drei Lager mit je 96 Ereignissen und die Plattform mit 48 Ereignissen. Der öffentliche Betrieb erfordert einen bereitgestellten Zielhost und autorisierten DNS-Zugang. Die Rücksicherung auf dem Zielhost und native Linux- und Windows-Abnahmen sind noch offen.

## Betriebsgrenzen

Eine SQLite-Sperre verhindert, dass zwei Dienstprozesse dieselbe Ereignisdatenbank gleichzeitig beschreiben. Der Dienst gibt die Sperre beim Herunterfahren frei. Der Konfigurationstest weist identische Zugangsschlüssel zwischen Lagerteam und Föderation ab. Der Betriebsstand hat HTTP-Proben für Erreichbarkeit und Zugriff auf die Ereignisdatenbank. Beide sind ohne Zugangsdaten abrufbar und geben keine Bestandsdaten aus. Compose bindet die Bereitschaftsprobe an die internen Dienstports.

Die Quellenprüfungen für Sperre, Sicherung und erneutes Öffnen sowie die Compose-Konfigurationsprüfung sind bestanden. Der Pakettest startete einen zweiten Lagerprozess gegen dasselbe Datenverzeichnis und bestätigte den kontrollierten Startabbruch. Der verwendete Build ist `2026-12-29-betrieb-stabil`. Die lokalen Zustandsproben und die Föderations-API antworten auf allen vier Ports.

Ein paralleler Paketbau hatte die gemeinsam installierte Rechen-Engine überschrieben und dadurch den Föderationstest beim Start unterbrochen. Der Paketbau kopiert die geprüfte Engine jetzt direkt ins Paket. Eine explizite Installation ersetzt die Datei atomar. Paketbau, Installation und Föderationstest wurden anschließend erfolgreich wiederholt.
