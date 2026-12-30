# Plattformprojektion

Die Plattform hält Vorentwürfe und Aufträge nach Profil getrennt. Beim Start stellt sie die Leseansichten aus den gespeicherten Ereignissen wieder her. Laufende Änderungen werden nach Abschluss des Schreibvorgangs einzeln eingetragen. Beim Laden der Entwurfsübersicht muss der Dienst das gemeinsame Ereignisprotokoll nicht erneut durchsuchen.

Für Kollektionen führt die Plattform pro Profil die Menge der referenzierten Bauteile aus aktiven Kollektionen. Mehrere aktive Kollektionen desselben Profils zählen bei einer Position einmal. Archivierung und Wiederherstellung ändern die Zählung, sobald sich die Menge aktiver Referenzen für ein Profil ändert. Die eigene Auswahl ist in der Anzeige anderer Profile abgezogen.

`tests/plattformprojektion.mjs` prüft die Trennung der Profile, den erneuten Aufbau nach jedem Ereignis und aktive Mehrfachmitgliedschaften gegen eine unabhängige SQLite-Abfrage. Die gespeicherten Zwischensichten bleiben nach weiteren Entwurfsprüfungen, Buchungen und Änderungen der Kollektionen unverändert.

Mit 500 Profilen und 20.500 Ereignissen benötigten 20 Abrufe im lokalen Node-Prozess ungefähr 10 ms beim Neuaufbau und 0,27 ms über die bestehende Projektion. Der Test verglich je Abruf die Anzahl eigener Entwürfe und fremder Interessierter. HTTP-Übertragung und Serialisierung waren nicht Teil der Messung.
