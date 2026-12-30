# Bestandsgrundlage eines Vorentwurfs

Ein vorhandener Vorentwurf kann beim Speichern oder Duplizieren je Bauteil auf einen eigenen gespeicherten Stand verweisen. Die Referenz besteht aus Entwurfskennung, Revision und Positionsindex. Der Dienst liest die Bauteilangaben aus dieser unveränderlichen Revision. So bleiben Maße, Toleranzen, Verteilungen und Herkunft verfügbar, wenn ein Lager die Position vom Angebot nimmt. Der Verweis wird zusammen mit der neuen Revision gespeichert.

Die aktuelle Stückliste und Buchung verwenden den Live-Bestand. Ein nicht angebotenes Bauteil lässt sich weiterhin im Vorentwurf prüfen. Die Reservierungsanfrage wird vom Lager abgewiesen. Hat das Lager ein neueres Aufmaß veröffentlicht, weist die Stückliste darauf hin. Die Bearbeitung kann es pro Position bewusst übernehmen. Beim Speichern prüft die Plattform die erwartete Messrevision gegen die aktuelle. Eine dazwischen veröffentlichte Nachmessung führt zu einem Konflikt und einer Katalogaktualisierung.

Die Vorprüfung speichert die vorhandene technische Bauteilgrundlage. Durch eine Variante entfernte Toleranzen und Verteilungen werden wieder verwendet, wenn das Nennmaß auf der jeweiligen Achse wiederhergestellt wird. Die Stückliste zeigt die aktuellen Reservierungsmöglichkeiten neben dem geplanten Bedarf.

## Abnahme

Der Föderationstest erfasst ein Bauteil, erstellt einen Entwurf, ändert das Aufmaß im Lager und nimmt die Position aus dem Angebot. Er prüft das Bearbeiten und Duplizieren aus dem dokumentierten Entwurfsstand, eine abgelehnte Referenz auf einen fremden Entwurf, eine abgelehnte Reservierung und nach erneuter Freigabe den Übergang zur neuen Messrevision. Der Browsertest übernimmt die Nachmessung bei einem mitgelieferten Entwurf und prüft die gespeicherte Revision. Die isolierten Tests bestätigen auch die Anzeige des neueren Aufmaßes und erneut wirksame Maßtoleranzen.

Die Quellenprüfungen und der Pakettest mit getrennten Prozessen sind bestanden. `2026-12-29-entwurfsnachweis` läuft in beiden Demos. Die Zielprüfung bestätigt den Revisionsvertrag sowie die 36 Bauteile aus drei Lagern und sechs geprüften Vorentwürfe.

- [Materiallager](http://127.0.0.1:4381/)
- [Plattform](http://127.0.0.1:4380/)
