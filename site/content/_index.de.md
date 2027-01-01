+++
title = "stromkennzeichnung"
template = "index.html"

[extra.text]
eyebrow = "Rust · Python · Kommandozeile · Open Source"
headline = "Stromkennzeichnung berechnen,"
accent = "aus Ihren Lieferungen und Einkäufen"
lede = "Stromlieferanten müssen angeben, woraus ihr Strom besteht (§ 42 EnWG). Geben Sie ein, was Sie geliefert haben und woher es kam. Sie erhalten jeden Mix, den das Gesetz verlangt, mit CO₂ und radioaktivem Abfall je Kilowattstunde und Anteilen, die 100 % ergeben. Gas und Wasserstoff (§ 42d EnWG) gehen ebenso."
start = "Kennzeichnung berechnen"
learn = "Was ist die Stromkennzeichnung?"
label_title = "Eine Kennzeichnung für 2025."
label_caption = "Von 99.999.100 kWh gingen 39.999.100 an Kunden eines Ökostromprodukts, mit 40.000 norwegischen Herkunftsnachweisen; die Herkunft des Rests ist unbekannt."
label_legend = "Stromerzeugung in Deutschland: BDEW, 13.04.2026. Mix unbekannter Herkunft: Beispielwerte."
label_link = "Wie diese Werte entstehen"
mixes = ["Gesamt", "Ökostrom", "Verbleibend", "Deutschland"]
co2 = "CO₂ in g/kWh"
waste = "Radioaktiver Abfall in g/kWh"
steps = "Von Ihren Daten zur Rechnung"
why = "Was es Ihnen abnimmt"
faq = "Fragen und Antworten"

[[extra.steps]]
title = "Werte des Jahres holen"
text = "Der BDEW veröffentlicht die Stromerzeugung in Deutschland im April und stellt registrierten Lieferanten den Mix unbekannter Herkunft bereit."

[[extra.steps]]
title = "Einen Fall ausfüllen"
text = "Eine JSON-Datei: gelieferte kWh je Produkt, Einkäufe, entwertete Herkunftsnachweise."
code = "uvx stromkennzeichnung --example case.json"

[[extra.steps]]
title = "Kennzeichnung ausgeben"
text = "Als Tabelle oder als JSON. Geht etwas nicht auf, sagt eine Meldung, was und um wie viel."
code = "uvx stromkennzeichnung case.json"

[[extra.steps]]
title = "Auf jede Rechnung setzen"
text = "Fragen Sie aus Rust oder Python ab, welche Mixe die Rechnung eines Kunden zeigen muss."
code = "label.bill(\"Ökostrom\")"

[[extra.cards]]
title = "Jeder Mix, den das Gesetz nennt"
text = "Gesamt, Unternehmen, jedes Produkt, verbleibend, Mieterstrom, die Stromerzeugung in Deutschland und der Mix unbekannter Herkunft. Jeder nennt seinen Paragrafen."

[[extra.cards]]
title = "Anteile, die 100 % ergeben"
text = "Nach einem festen Verfahren, das den EEG-geförderten Anteil nie verändert. Der ungerundete Anteil bleibt lesbar."

[[extra.cards]]
title = "Fehler werden abgelehnt"
text = "Eine Kilowattstunde ohne Herkunft, ein Nachweis zu viel, Werte aus dem falschen Jahr: Die Meldung nennt Lieferung und Menge."

[[extra.cards]]
title = "An der Quelle geprüft"
text = "Die Tests rechnen die Beispiele des BDEW-Leitfadens nach und zufällige Portfolios auf einem zweiten Weg."

[[extra.cards]]
title = "Die drei Werte fürs Register"
text = "Was das Umweltbundesamt jedes Jahr abfragt (§ 30 HkRNDV), fertig zum Übertragen."

[[extra.cards]]
title = "Ihre Daten bleiben bei Ihnen"
text = "Es läuft auf Ihrem Rechner, öffnet keine Verbindung und speichert nichts."

[[extra.faq]]
q = "Was ist die Stromkennzeichnung?"
a = "Die Stromkennzeichnung sagt Kunden, aus welchen Energieträgern der Strom ihres Lieferanten in einem Jahr stammte und wie viel CO₂ und radioaktiver Abfall je Kilowattstunde anfiel. § 42 des Energiewirtschaftsgesetzes (EnWG) verlangt sie auf Rechnungen, in Werbung und auf der Website des Lieferanten."

[[extra.faq]]
q = "Wer muss eine Stromkennzeichnung veröffentlichen?"
a = "Alle, die in Deutschland Strom an Letztverbraucher verkaufen, auch wer Mieterstrom verkauft. Eine Mindestgröße nennt das Gesetz nicht. Nur Strom, den sich ein Gebäude nach § 42b EnWG teilt, braucht keine."

[[extra.faq]]
q = "Bis wann muss die neue Stromkennzeichnung da sein?"
a = "Bis 1. Juli, mit den Werten des Vorjahres (§ 42 Abs. 1 EnWG). Die Stromerzeugung in Deutschland veröffentlicht der BDEW im April."

[[extra.faq]]
q = "Warum zeigt ein Ökostromprodukt nicht 100 % Erneuerbare mit Herkunftsnachweis?"
a = "Weil jeder Kunde den EEG-geförderten Anteil der deutschen Stromerzeugung erhält, 50,9 % für 2025, und dieser jeden anderen Energieträger anteilig mindert (§ 42 Abs. 3a EnWG). Ein vollständig mit Nachweisen gedecktes Produkt zeigt 49,1 % Erneuerbare mit Herkunftsnachweis und 50,9 % Erneuerbare, gefördert nach dem EEG."

[[extra.faq]]
q = "Was ist Strom unbekannter Herkunft?"
a = "An der Börse gekaufter Strom, Strom aus eigenen Anlagen mit Marktprämie und jede Menge ohne bekannte Quelle. Er zählt mit dem um Erneuerbare bereinigten ENTSO-E-Mix für Deutschland (§ 42 Abs. 4 EnWG). Der BDEW stellt ihn registrierten Lieferanten bereit; dieses Paket enthält ihn nicht."

[[extra.faq]]
q = "Zeichnet es die Grafik, die das Gesetz verlangt?"
a = "Nein. Sie erhalten alle Werte fertig zum Drucken; die Gestaltung ist Ihre. Eine Form schreibt das Gesetz nicht vor."

[[extra.faq]]
q = "Gibt es auch eine Kennzeichnung für Gas und Wasserstoff?"
a = "Ja, seit dem 1. Januar 2027 (§ 42d EnWG). Jede Rechnung zeigt, welcher Anteil des Gases dieses Kunden erneuerbar oder kohlenstoffarm war, und das CO₂; einmal im Jahr zeigt der Lieferant dasselbe für alle Kunden. Dieses Paket berechnet beides."

[[extra.faq]]
q = "Wie viel CO₂ je kWh hat Erdgas auf der Gasrechnung?"
a = "181,4 g je abgerechneter kWh, nach den Standardwerten der EBeV 2030. Die verbreiteten 201 g gehören zum Heizwert; Gas wird aber nach dem Brennwert abgerechnet."

[[extra.faq]]
q = "Ist das Rechtsberatung?"
a = "Nein. Berechnet wird, was das Gesetz und der Leitfaden des BDEW beschreiben; zu jedem Mix steht der Paragraf. Ob Ihre Daten stimmen, prüfen Sie."
+++
