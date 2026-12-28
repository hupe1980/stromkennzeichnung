+++
title = "Die Regeln"
description = "Welche Mixe es gibt, wie jeder Wert berechnet und gerundet wird, was auf welche Rechnung gehört und was das Register abfragt."
slug = "regeln"
weight = 30

[extra]
search_title = "§ 42 EnWG erklärt: die Mixe der Stromkennzeichnung"
+++

Rechtsgrundlage sind § 42 und § 42a EnWG und § 30 HkRNDV; eine Einführung gibt
[Die Stromkennzeichnung erklärt](@/docs/label.de.md). Wo das Gesetz den Weg offenlässt, folgt dieses Paket dem
Leitfaden „Stromkennzeichnung“ des BDEW in der Fassung ab dem Bilanzierungsjahr 2025. Der Leitfaden ist eine Empfehlung,
kein Gesetz.

## Die Mixe {#mixes}

| Mix | Was er beschreibt | Grundlage |
|---|---|---|
| Gesamtenergieträgermix (`total`) | Alle Lieferungen an Letztverbraucher, ohne den EEG-geförderten Anteil | § 42 Abs. 1 Nr. 1 EnWG |
| Unternehmensverkaufsmix (`sales`) | Dasselbe mit EEG-gefördertem Anteil, wenn kein Produkt abweicht | § 42 Abs. 3 Satz 2 EnWG |
| Produktmix (`product`) | Ein Produkt mit eigenem Mix | § 42 Abs. 3 Satz 1 EnWG |
| Verbleibender Energieträgermix (`remaining`) | Was ohne alle Produkte übrig bleibt | § 42 Abs. 3 Satz 1 EnWG |
| Mieterstrommix (`tenants`) | Ein Gebäude: Strom vom Dach und die übrige Versorgung | § 42a Abs. 5 EnWG |
| Deutschland (`german`) | Stromerzeugung in Deutschland, zum Vergleich | § 42 Abs. 2 EnWG |

Namen machen keine Produkte: Haben alle Lieferungen dieselben Anteile, gerundet wie unten, weicht kein Produkt ab. Ein
Lieferant mit einem Mix für alle, auch ein reiner Ökostromanbieter, zeigt den Unternehmensverkaufsmix; Produktmixe und
einen verbleibenden Mix gibt es dann nicht. Neben einem abweichenden Produkt behalten Produkte mit gleichen Anteilen
ihre eigenen Länder und ihr eigenes CO₂. Geben Sie sie als eines ein, um sie als eines zu zeigen.

## Der EEG-geförderte Anteil {#eeg}

Jeder Kunde erhält den EEG-geförderten Anteil der deutschen Stromerzeugung, 50,9 % für 2025. Er mindert jeden anderen
Energieträger anteilig (§ 42 Abs. 3a EnWG): Aus 60 % werden 60 % × (1 − 0,509) = 29,46 %. CO₂ und Abfall sinken um
denselben Faktor.

Mieterstrom, gefördert nach dem EEG, ist ausgenommen, im Mix eines Gebäudes wie im Unternehmensverkaufsmix
(§ 42a Abs. 5 EnWG). Kommen 40 % vom Dach, beträgt der EEG-geförderte Anteil
60 % × 0,509 = 30,54 %.

## Unbekannte Herkunft {#unknown}

Für Strom ohne bekannte Quelle gilt der um Erneuerbare bereinigte ENTSO-E-Mix für Deutschland (§ 42 Abs. 4 EnWG). Er
enthält noch einen kleinen Anteil Erneuerbarer aus Nachweisen, die niemand genutzt hat. Die Kennzeichnung zeigt ihn
unter „Erneuerbare Energien mit Herkunftsnachweis“, obwohl er kein Land hat und im Register nicht zählt.

Kunden müssen erfahren, woraus dieser Mix besteht (§ 42 Abs. 4 Satz 3 EnWG), damit sie sehen, ob Erneuerbare in einer
Kennzeichnung aus ihm stammen ([Bundestagsdrucksache 17/6072](https://dserver.bundestag.de/btd/17/060/1706072.pdf),
Seite 87). Deshalb liefert `bill` ihn als letzten. `unknown()` liefert ihn allein, mit den kWh, die mit ihm gerechnet
wurden.

## Erneuerbare brauchen Nachweise {#renewables}

Strom aus erneuerbaren Energien zählt nur mit entwerteten Herkunftsnachweisen, als EEG-geförderter Anteil oder als Teil
des Mixes unbekannter Herkunft (§ 42 Abs. 5 EnWG). Ein Nachweis steht für 1 MWh. Die Lieferung wird aufgerundet: 85.100
kWh brauchen 86 Nachweise, die Kennzeichnung zählt 85.100 kWh. Das gilt für jede Lieferung, die Sie eingeben; Tarife,
die allein Nachweise decken, haben dieselben Anteile: Als ein Produkt eingegeben, werden sie nur einmal aufgerundet.
Jeder Mix mit Nachweisen nennt deren Länder, nach ihrem Anteil an den Nachweisen.

## CO₂ und radioaktiver Abfall {#environment}

CO₂ kommt mit jedem Einkauf, als ein Wert für dessen ganzen Mix, und wird über die kWh gemittelt. Abfall sind 0,0027 g
je kWh Strom aus Kernkraft. Die Kennzeichnung zeigt CO₂ in ganzen g und Abfall mit 4 Nachkommastellen.

## Rundung {#rounding}

1. Alles wird exakt gerechnet. Gerundet wird nur der fertige Anteil.
2. Jeder Anteil wird kaufmännisch auf eine Nachkommastelle gerundet.
3. Ergeben die Anteile nicht 100 %, werden alle abgerundet, und die fehlenden Einheiten gehen an die mit dem größten Rest.
   Der EEG-geförderte Anteil behält immer seine kaufmännische Rundung; so sehen alle Kunden denselben.

Der BDEW erlaubt ganze Prozent oder eine Nachkommastelle und verlangt eine Nachkommastelle, sobald ein Anteil unter 1 %
liegt; eine Nachkommastelle ist immer richtig. Der Leitfaden verlangt Anteile, die 100 % ergeben, und nennt kein
Verfahren; Punkt 3 ist das dieses Pakets. `percent` ist der Anteil zum Drucken, `exact` der ungerundete.

## Ein Beispiel, Schritt für Schritt {#example}

Die Kennzeichnung auf der [Startseite](@/_index.de.md): 39.999.100 kWh gingen an Kunden eines Ökostromprodukts, mit 40.000
Herkunftsnachweisen, und 60.000.000 kWh unbekannter Herkunft an alle anderen.

| Wert | Rechnung | Genau | Gezeigt |
|---|---|---|---|
| Kohle, verbleibender Mix | 64,4 % × (1 − 0,509) | 31,6204 % | 31,6 % |
| Erneuerbare mit Nachweis, Ökostromprodukt | 100 % × (1 − 0,509) | 49,1 % | 49,1 % |
| CO₂, verbleibender Mix | 775 g × (1 − 0,509) | 380,525 g | 381 g |
| CO₂, Gesamtmix | 60.000.000 × 775 g ÷ 99.999.100 | 465,0042 g | 465 g |
| Kohle, Gesamtmix | 60.000.000 × 64,4 % ÷ 99.999.100 | 38,6403 % | 38,7 % |

Warum 38,7 und nicht 38,6? Kaufmännisch gerundet ergibt der Gesamtmix 2,2 + 38,6 + 16,4 + 1,6 + 41,1 = 99,9 %. Deshalb
werden alle Anteile abgerundet, zusammen 99,8 %, und die zwei fehlenden Zehntel gehen an die größten Reste: Erneuerbare
(41,0795 %) und Kohle (38,6403 %, knapp vor Erdgas mit 16,4401 %).

## Was auf welche Rechnung gehört {#bills}

| Kunde | Mixe | Aufruf |
|---|---|---|
| Eines Lieferanten ohne abweichende Produkte | Gesamt, Unternehmen, Deutschland | `bill(&[])` |
| Mit Produkt | Gesamt, das Produkt, verbleibend, Deutschland | `bill(&["Ökostrom"])` |
| Ohne Produkt | Gesamt, verbleibend, Deutschland | `bill(&[])` |
| Nach einem Produktwechsel | Gesamt, beide Produkte, verbleibend, Deutschland | `bill(&["A", "B"])` |
| Mit einem Produkt, das jünger ist als das Jahr der Kennzeichnung | Wie ohne Produkt, mit einem Satz zur Begründung | `bill(&[])` |
| Mieter mit Mieterstrom | Gesamt, Mieterstrommix, Deutschland | `tenants(…)` |

Zu allen gehört der Mix unbekannter Herkunft, wenn der Lieferant solchen Strom hatte. Der Leitfaden des BDEW führt ihn
nicht auf.

## Das Register {#register}

Lieferanten melden dem Umweltbundesamt bis 1. Juli drei Werte für das Vorjahr (§ 30 Abs. 5 HkRNDV):

| Wert | Feld |
|---|---|
| Erneuerbare mit Herkunftsnachweis im Gesamtmix, wie angezeigt | `renewable_percent` |
| An Letztverbraucher gelieferte kWh | `delivered_kwh` |
| kWh Erneuerbare mit entwerteten Nachweisen, vor Abzug des EEG-geförderten Anteils | `guaranteed_kwh` |

Der dritte Wert geteilt durch den zweiten ist nicht der erste: Der erste enthält auch die Erneuerbaren im Strom
unbekannter Herkunft.

## Wie es geprüft wird {#checks}

Die Tests rechnen die Beispiele des Leitfadens auf den Seiten 14, 40, 49, 90, 92 und 93 nach und die veröffentlichte
Kennzeichnung eines Lieferanten mit Mieterstrom. Zufällige Portfolios werden auf einem zweiten Weg berechnet, und jeder
ihrer Mixe muss 100 % ergeben.
