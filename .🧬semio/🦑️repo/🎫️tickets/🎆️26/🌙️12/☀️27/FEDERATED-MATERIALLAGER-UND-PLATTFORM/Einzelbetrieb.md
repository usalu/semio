# Getrennter Betrieb von Plattform und Materiallagern

Ein Betreiber gibt der Auslieferung einen DNS-Namen und das private Manifest seines Diensts. Der Dienst und Caddy laufen auf demselben Host. Das Manifest veröffentlicht neben der öffentlichen Route nur den gewählten Anwendungscontainer. Die Dienstdatei, das SQLite-Volume und die TLS-Dateien bleiben pro Installation getrennt.

Entwurfsplattformen können mehrere vorhandene Materiallager über HTTPS einbinden. Materiallager können für jede Plattform einen eigenen Zugangsschlüssel hinterlegen. Die Dienstprüfung lehnt Demo-Manifeste, im URL eingebettete Zugangsdaten, uneindeutige Lagerursprünge und mehrfach verwendete Schlüssel ab. Unter Diensten erscheint standardmäßig die öffentliche Adresse der konfigurierten Lager. Lagerbetreibende können Plattformlinks ergänzen.

## Abnahme

- `tests/deployment.json` bildet zwei Lager und zwei unabhängig konfigurierte Plattformen ab.
- Ajv prüft das Manifest gegen das veröffentlichte JSON-Schema. Die Manifestprüfung vergleicht Dienste, Routen, Netzwerke, Datenträger und private Mounts. Der gebaute Installationsbefehl schreibt beide Einzelvarianten in getrennte Betriebsordner.
- Der Integrationstest startet vier unabhängige Dienstinstanzen über lokale HTTP-Testadressen. Die erste Plattform sieht zwei Lager und die zweite eines davon. Die erste reserviert zwei Stück. Die frei verfügbare Menge sinkt anschließend auch in der zweiten Plattform. Die dortige Auftragsliste bleibt leer.
- Der Test der erzeugten HTTPS-Konfiguration deckt Routen und Ursprünge ab. Öffentliche DNS-Auflösung, Zertifikatsausstellung und der Containerstart auf nativem Linux gehören zur ausstehenden Abnahme des Zielhosts.
- Die Manifestprüfung, der Installationsbefehl und die vier Dienstinstanzen liefen erfolgreich gegen das Paket `2026-12-29-getrennte-betreiber`. Beide lokalen Demos laufen mit diesem Paket. Die Live-Projektionen zeigen drei erreichbare Lager, 36 Bauteilpositionen und sechs geprüfte Vorentwürfe. Der Browser-Build ist bytegleich mit dem zuvor abgenommenen Paket.
