# Maßunsicherheit und Zuschnitte

Lagerpositionen können je Achse eine Toleranz und eine Gleich-, Normal- oder Dreiecksverteilung tragen. Die Oberfläche zeigt das Maßband aus der angegebenen Toleranz und den Einzelquantilen. Diese Intervalle beschreiben die Achsen getrennt. Sie liefern keine gemeinsame Wahrscheinlichkeit für das Bauteil.

Die Geometrie, der CAD-Export und Nest verwenden die Nennmaße. Die Vorprüfung der Statik verwendet für die Länge die bisherige obere Grenze. Für einen Zuschnitt, dessen geplantes Maß innerhalb des Nennmaßes liegt, aber größer als die untere Grenze dieser Achse ist, zeigen Stückliste und Vorprüfung einen Hinweis zum Nachmessen. Geänderte Maße übernehmen die Verteilung der ursprünglichen Achse nicht. Die Ausgangswerte bleiben als Teil des Bestandsdatensatzes im Entwurf nachvollziehbar.

Die Rechenprüfung vergleicht mit SQLite. Die Föderationsprüfung erfasst zwei Maßverteilungen samt separaten Toleranzen, prüft die Speicherung und bewertet einen Zuschnitt. Chromium hat Breite und Höhe unabhängig im Erfassungsformular eingestellt. Das [macOS-Paket](/Users/ueli/.mit-bestand/releases/2026-12-28-massband) enthält die Umsetzung. DNS und öffentlicher Betrieb bleiben offen.

Das Lager kann nach einer erneuten Messung das Maßband einer vorhandenen Position revidieren. Die Herkunft je geänderter Achse bleibt getrennt von der Herkunft des Nennmaßes sichtbar. Ein Test bestätigt die Revision, die Dokumentreferenz und die Abweisung einer veralteten Änderung. Bestehende Entwurfsstände bleiben nachvollziehbar.

Der Pakettest in getrennten Prozessen und der Wechsel der laufenden Demo sind eingereiht. Beide warten auf die Speicherfreigabe des gemeinsam genutzten Rechners. Bis zum Wechsel bleibt der vorherige Stand erreichbar. Der separate Build mit der Nachmessung und seine Föderations- und Browser-Prüfungen warten ebenfalls auf Ausführung.
