# Text overlay vertical caret goal

After a vertical arrow move, the canvas text overlay retained its original horizontal goal even after Home or End. A subsequent vertical move therefore jumped back to the old column instead of following the new caret position. The mounted red cases showed Down–Home–Down ending at offset 13 instead of 10 and Down–End–Down at 11 instead of 14 (run 20261230T040145594Z-16875-gt2dh4).

Home and End now clear the remembered vertical goal before selecting their new line boundary. The neutral three-line fixture is schema validated with Ajv; D3 independently chooses the nearest target stop. The full mounted overlay suite passed 18/18 in run 20261230T040231291Z-40446-nyibpg, including existing composition and selection cases. No browser build or real device run was performed.
