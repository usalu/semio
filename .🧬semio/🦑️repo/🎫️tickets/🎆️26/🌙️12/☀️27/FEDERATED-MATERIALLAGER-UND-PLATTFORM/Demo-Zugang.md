# Zugang zu den lokalen Demos

Die [Plattform](http://127.0.0.1:4380/) ist im geöffneten Browser-Tab mit Mira Engel angemeldet. Das [Materiallager](http://127.0.0.1:4381/) ist im bestehenden Berlin-Tab mit dem Team-Profil angemeldet.

Der neue Paketstand verwendet beim Start im lokalen Demo-Modus den vorhandenen Team-Schlüssel des jeweiligen Datenverzeichnisses weiter. Ein anderes Demo-Datenverzeichnis erhält einen eigenen zufälligen Schlüssel. Der Lagerdienst gibt Team-Schlüssel in seiner Informationsschnittstelle nicht aus und verlangt für Bestandszugriffe weiterhin den gültigen Schlüssel.

`tests/demo-zugang.mjs` prüft die Anmeldung mit dem Schlüssel des vorherigen Starts, die Trennung zweier Demo-Datenverzeichnisse und den verweigerten anonymen Zugriff.

Der Pakettest der laufenden Freigabe `2026-12-29-bauteiltypologien` bestätigte, dass der vorhandene Team-Zugang beim Neustart erhalten bleibt. Die lokale Demo verwendet dafür den gespeicherten Schlüssel. Die Berechtigungsprüfung für Lagerzugriffe bleibt aktiv.
