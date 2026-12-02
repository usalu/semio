"""🖋️ A checked timber rocks on a split bearing between half-buried tyre stops."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['larch-weathered', 'larch-fresh', 'steel-galvanised', 'steel-painted', 'steel-worn', 'rubber-tyre', 'concrete']
NOTES=text(*["A checked timber rocks on a split bearing between half-buried tyre stops.","Ein rissiger Holzbalken kippt zwischen halb eingegrabenen Reifenanschlägen auf einem geteilten Lager."])
DECISIONS=bilingual_decisions([["Open tyre arches, steel grips and solid timber grain.","Offene Reifenbögen, Stahlgriffe und Holzmaserung."],["Worn T-grips, fresh seat and split bearing.","Blank gegriffene T-Griffe, neuer Sitz und Lager."],["Timber rail, seats and stops.","Holzbalken, Sitze und Anschläge."],["Opposed seats on a single fulcrum.","Gegenüberliegende Sitze auf einem Drehpunkt."]],["A checked timber rocks on a split bearing between half-buried tyre stops.","Ein rissiger Holzbalken kippt zwischen halb eingegrabenen Reifenanschlägen auf einem geteilten Lager."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foundation footing W y/12 6 0,0,0,196,225 0,29,0,196,225
all post post W y/12 2 0,25,0,63,65 0,409,0,63,65
all pivot post K z/2 2 0,420,-113,75,75 0,420,113,75,75
all beam beam W x/12 0 -1726,277.224,0,100,70 1724,884.424,0,100,70
all saddlefore beam-fore W x/9 1 1223,900.248,0,22,171 1787,999.512,0,22,171
all uprightfore beam-fore K y/2 3 1125,880,0,16,16 1072,1200,0,16,16
all handlefore beam-fore W z/2 4 1072,1199,-181,15,15 1072,1199,181,15,15
50/100 gripfore-131 beam-fore K z/2 4 1072,1199,-177,17,17 1072,1199,-85,17,17
50/100 gripfore131 beam-fore K z/2 4 1072,1199,85,17,17 1072,1199,177,17,17
50 rubberfore0 tyre-fore K y/2 5 1722,12,0,49,49 1714.436,69.458,0,49,49
50 rubberfore1 tyre-fore K y/2 5 1714.436,69.458,0,49,49 1692.258,123,0,49,49
50 rubberfore2 tyre-fore K y/2 5 1692.258,123,0,49,49 1656.978,168.978,0,49,49
50 rubberfore3 tyre-fore K x/2 5 1611,204.258,0,49,49 1656.978,168.978,0,49,49
50 rubberfore4 tyre-fore K x/2 5 1557.458,226.436,0,49,49 1611,204.258,0,49,49
50 rubberfore5 tyre-fore K x/2 5 1500,234,0,49,49 1557.458,226.436,0,49,49
50 rubberfore6 tyre-fore K x/2 5 1442.542,226.436,0,49,49 1500,234,0,49,49
50 rubberfore7 tyre-fore K x/2 5 1389,204.258,0,49,49 1442.542,226.436,0,49,49
50 rubberfore8 tyre-fore K x/2 5 1343.022,168.978,0,49,49 1389,204.258,0,49,49
50 rubberfore9 tyre-fore K y/2 5 1307.742,123,0,49,49 1343.022,168.978,0,49,49
50 rubberfore10 tyre-fore K y/2 5 1285.564,69.458,0,49,49 1307.742,123,0,49,49
50 rubberfore11 tyre-fore K y/2 5 1278,12,0,49,49 1285.564,69.458,0,49,49
100 rubberfore0 tyre-fore K y/2 5 1722,12,0,49,49 1705.101,96.956,0,49,49
100 rubberfore1 tyre-fore K y/2 5 1705.101,96.956,0,49,49 1656.978,168.978,0,49,49
100 rubberfore2 tyre-fore K x/2 5 1584.956,217.101,0,49,49 1656.978,168.978,0,49,49
100 rubberfore3 tyre-fore K x/2 5 1500,234,0,49,49 1584.956,217.101,0,49,49
100 rubberfore4 tyre-fore K x/2 5 1415.044,217.101,0,49,49 1500,234,0,49,49
100 rubberfore5 tyre-fore K x/2 5 1343.022,168.978,0,49,49 1415.044,217.101,0,49,49
100 rubberfore6 tyre-fore K y/2 5 1294.899,96.956,0,49,49 1343.022,168.978,0,49,49
100 rubberfore7 tyre-fore K y/2 5 1278,12,0,49,49 1294.899,96.956,0,49,49
200 rubberfore0 tyre-fore K y/2 5 1722,12,0,49,49 1692.258,123,0,49,49
200 rubberfore1 tyre-fore K x/2 5 1611,204.258,0,49,49 1692.258,123,0,49,49
200 rubberfore2 tyre-fore K x/2 5 1500,234,0,49,49 1611,204.258,0,49,49
200 rubberfore3 tyre-fore K x/2 5 1389,204.258,0,49,49 1500,234,0,49,49
200 rubberfore4 tyre-fore K x/2 5 1307.742,123,0,49,49 1389,204.258,0,49,49
200 rubberfore5 tyre-fore K y/2 5 1278,12,0,49,49 1307.742,123,0,49,49
500 rubberfore0 tyre-fore K y/2 5 1722,12,0,49,49 1656.978,168.978,0,49,49
500 rubberfore1 tyre-fore K x/2 5 1500,234,0,49,49 1656.978,168.978,0,49,49
500 rubberfore2 tyre-fore K x/2 5 1343.022,168.978,0,49,49 1500,234,0,49,49
500 rubberfore3 tyre-fore K y/2 5 1278,12,0,49,49 1343.022,168.978,0,49,49
all saddleaft beam-aft L x/9 0 -1787,370.488,0,22,171 -1223,469.752,0,22,171
all uprightaft beam-aft K y/2 3 -1125,484,0,16,16 -1178,804,0,16,16
all handleaft beam-aft W z/2 4 -1178,803,-181,15,15 -1178,803,181,15,15
50/100 gripaft-131 beam-aft K z/2 4 -1178,803,-177,17,17 -1178,803,-85,17,17
50/100 gripaft131 beam-aft K z/2 4 -1178,803,85,17,17 -1178,803,177,17,17
50 rubberaft0 tyre-aft K y/2 5 -1278,12,0,49,49 -1285.564,69.458,0,49,49
50 rubberaft1 tyre-aft K y/2 5 -1285.564,69.458,0,49,49 -1307.742,123,0,49,49
50 rubberaft2 tyre-aft K y/2 5 -1307.742,123,0,49,49 -1343.022,168.978,0,49,49
50 rubberaft3 tyre-aft K x/2 5 -1389,204.258,0,49,49 -1343.022,168.978,0,49,49
50 rubberaft4 tyre-aft K x/2 5 -1442.542,226.436,0,49,49 -1389,204.258,0,49,49
50 rubberaft5 tyre-aft K x/2 5 -1500,234,0,49,49 -1442.542,226.436,0,49,49
50 rubberaft6 tyre-aft K x/2 5 -1557.458,226.436,0,49,49 -1500,234,0,49,49
50 rubberaft7 tyre-aft K x/2 5 -1611,204.258,0,49,49 -1557.458,226.436,0,49,49
50 rubberaft8 tyre-aft K x/2 5 -1656.978,168.978,0,49,49 -1611,204.258,0,49,49
50 rubberaft9 tyre-aft K y/2 5 -1692.258,123,0,49,49 -1656.978,168.978,0,49,49
50 rubberaft10 tyre-aft K y/2 5 -1714.436,69.458,0,49,49 -1692.258,123,0,49,49
50 rubberaft11 tyre-aft K y/2 5 -1722,12,0,49,49 -1714.436,69.458,0,49,49
100 rubberaft0 tyre-aft K y/2 5 -1278,12,0,49,49 -1294.899,96.956,0,49,49
100 rubberaft1 tyre-aft K y/2 5 -1294.899,96.956,0,49,49 -1343.022,168.978,0,49,49
100 rubberaft2 tyre-aft K x/2 5 -1415.044,217.101,0,49,49 -1343.022,168.978,0,49,49
100 rubberaft3 tyre-aft K x/2 5 -1500,234,0,49,49 -1415.044,217.101,0,49,49
100 rubberaft4 tyre-aft K x/2 5 -1584.956,217.101,0,49,49 -1500,234,0,49,49
100 rubberaft5 tyre-aft K x/2 5 -1656.978,168.978,0,49,49 -1584.956,217.101,0,49,49
100 rubberaft6 tyre-aft K y/2 5 -1705.101,96.956,0,49,49 -1656.978,168.978,0,49,49
100 rubberaft7 tyre-aft K y/2 5 -1722,12,0,49,49 -1705.101,96.956,0,49,49
200 rubberaft0 tyre-aft K y/2 5 -1278,12,0,49,49 -1307.742,123,0,49,49
200 rubberaft1 tyre-aft K x/2 5 -1389,204.258,0,49,49 -1307.742,123,0,49,49
200 rubberaft2 tyre-aft K x/2 5 -1500,234,0,49,49 -1389,204.258,0,49,49
200 rubberaft3 tyre-aft K x/2 5 -1611,204.258,0,49,49 -1500,234,0,49,49
200 rubberaft4 tyre-aft K x/2 5 -1692.258,123,0,49,49 -1611,204.258,0,49,49
200 rubberaft5 tyre-aft K y/2 5 -1722,12,0,49,49 -1692.258,123,0,49,49
500 rubberaft0 tyre-aft K y/2 5 -1278,12,0,49,49 -1343.022,168.978,0,49,49
500 rubberaft1 tyre-aft K x/2 5 -1500,234,0,49,49 -1343.022,168.978,0,49,49
500 rubberaft2 tyre-aft K x/2 5 -1656.978,168.978,0,49,49 -1500,234,0,49,49
500 rubberaft3 tyre-aft K y/2 5 -1722,12,0,49,49 -1656.978,168.978,0,49,49
50 grain beam K x/2 0 -1150,415.6,71,3,3 -801,456.024,71,3,3
"""
def draw(a,s):
    plates(Kit("used-seesaw",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-seesaw",None,m),s,M,PLATES)
