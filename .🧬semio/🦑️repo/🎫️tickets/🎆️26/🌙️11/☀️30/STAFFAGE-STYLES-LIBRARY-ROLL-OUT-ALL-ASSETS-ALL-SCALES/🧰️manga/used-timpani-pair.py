"""🖋️ Two copper kettles ride on triangular castor bases under padded covers with mallets."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['copper', 'pet-film', 'chrome-steel', 'cast-iron', 'aluminium', 'rubber', 'padded-nylon', 'felt', 'hickory']
NOTES=text(*["Two copper kettles ride on triangular castor bases under padded covers with mallets.","Zwei Kupferkessel stehen auf dreieckigen Rollengestellen unter gepolsterten Hauben mit Schlägeln."])
DECISIONS=bilingual_decisions([["Tension screws, pedal linkage, wheels and mallets.","Spannschrauben, Pedalgestänge, Rollen und Schlägel."],["Pedal frames, rims and felt beaters.","Pedalrahmen, Reifen und Filzköpfe."],["Kettle curves and tuning frames.","Kesselwölbung und Stimmgestell."],["Two unequal bowls on rolling frames.","Zwei unterschiedlich große Kessel auf Rollgestellen."]],["Two copper kettles ride on triangular castor bases under padded covers with mallets.","Zwei Kupferkessel stehen auf dreieckigen Rollengestellen unter gepolsterten Hauben mit Schlägeln."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all bowla drum-a W y/2 0 0,284,463,49,49 0,315,463,126,126 0,426,463,260.4,260.4 0,580,463,331.08,331.08 0,766,463,368.28,368.28 0,823,463,372,372
all tension-hoopa hoop-a K y/2 2 0,808,463,387,387 0,842,463,387,387
all heada hoop-a W y/2 1 0,838,463,368,368 0,845,463,368,368
all covera cover-a L y/2 6 0,727,463,391,391 0,782,463,397,397 0,850,463,395,395 0,875,463,378,378 0,885,463,271.56,271.56
all malleta mallet-a W x/2 8 -200,895,563,7,7 178,901,422,7,7
all felta mallet-a K y/2 7 178,883,422,15,15 178,906,422,24,24 178,928,422,14,14
all pedestala drum-a K y/2 3 0,104,463,62,62 0,287,463,68,68 0,331,463,124,124
all spokea0 drum-a W x/2 4 0,144,463,18,18 444,97,463,18,18
all forka0 castor-a-1 K y/2 2 414,42,463,11,11 444,101,463,11,11
all wheela0 wheel-a-1 K z/2 5 414,37,450,37,37 414,37,476,37,37
all spokea1 drum-a W z/2 4 0,144,463,18,18 -222,97,847,18,18
all forka1 castor-a-2 K y/2 2 -252,42,847,11,11 -222,101,847,11,11
all wheela1 wheel-a-2 K z/2 5 -252,37,834,37,37 -252,37,860,37,37
all spokea2 drum-a W z/2 4 -222,97,79,18,18 0,144,463,18,18
all forka2 castor-a-3 K y/2 2 -252,42,79,11,11 -222,101,79,11,11
all wheela2 wheel-a-3 K z/2 5 -252,37,66,37,37 -252,37,92,37,37
all pedal-arma pedal-a W x/2 4 -460,72,463,14,14 -105,117,463,14,14
all toea pedal-a K x/8 5 -524,54,463,14,40 -438,76,463,14,55
50 screwa0 hoop-a K y/2 2 384,739,463,5,5 387,833,463,5,5
50 screwa1 hoop-a K y/2 2 310.663,739,688.71,5,5 313.09,833,690.473,5,5
50 screwa2 hoop-a K y/2 2 118.663,739,828.206,5,5 119.59,833,831.059,5,5
50 screwa3 hoop-a K y/2 2 -118.663,739,828.206,5,5 -119.59,833,831.059,5,5
50 screwa4 hoop-a K y/2 2 -310.663,739,688.71,5,5 -313.09,833,690.473,5,5
50 screwa5 hoop-a K y/2 2 -384,739,463,5,5 -387,833,463,5,5
50 screwa6 hoop-a K y/2 2 -310.663,739,237.29,5,5 -313.09,833,235.527,5,5
50 screwa7 hoop-a K y/2 2 -118.663,739,97.794,5,5 -119.59,833,94.941,5,5
50 screwa8 hoop-a K y/2 2 118.663,739,97.794,5,5 119.59,833,94.941,5,5
50 screwa9 hoop-a K y/2 2 310.663,739,237.29,5,5 313.09,833,235.527,5,5
100 screwa0 hoop-a K y/2 2 384,739,463,5,5 387,833,463,5,5
100 screwa1 hoop-a K y/2 2 271.529,739,734.529,5,5 273.65,833,736.65,5,5
100 screwa2 hoop-a K y/2 2 0,739,847,5,5 0,833,850,5,5
100 screwa3 hoop-a K y/2 2 -271.529,739,734.529,5,5 -273.65,833,736.65,5,5
100 screwa4 hoop-a K y/2 2 -384,739,463,5,5 -387,833,463,5,5
100 screwa5 hoop-a K y/2 2 -271.529,739,191.471,5,5 -273.65,833,189.35,5,5
100 screwa6 hoop-a K y/2 2 0,739,79,5,5 0,833,76,5,5
100 screwa7 hoop-a K y/2 2 271.529,739,191.471,5,5 273.65,833,189.35,5,5
200 screwa0 hoop-a K y/2 2 384,739,463,5,5 387,833,463,5,5
200 screwa1 hoop-a K y/2 2 118.663,739,828.206,5,5 119.59,833,831.059,5,5
200 screwa2 hoop-a K y/2 2 -310.663,739,688.71,5,5 -313.09,833,690.473,5,5
200 screwa3 hoop-a K y/2 2 -310.663,739,237.29,5,5 -313.09,833,235.527,5,5
200 screwa4 hoop-a K y/2 2 118.663,739,97.794,5,5 119.59,833,94.941,5,5
500 screwa0 hoop-a K y/2 2 384,739,463,5,5 387,833,463,5,5
500 screwa1 hoop-a K y/2 2 -192,739,795.554,5,5 -193.5,833,798.152,5,5
500 screwa2 hoop-a K y/2 2 -192,739,130.446,5,5 -193.5,833,127.848,5,5
all bowlb drum-b W y/2 0 0,284,-501,49,49 0,315,-501,126,126 0,426,-501,235.2,235.2 0,580,-501,299.04,299.04 0,766,-501,332.64,332.64 0,823,-501,336,336
all tension-hoopb hoop-b K y/2 2 0,808,-501,351,351 0,842,-501,351,351
all headb hoop-b W y/2 1 0,838,-501,332,332 0,845,-501,332,332
all coverb cover-b L y/2 6 0,727,-501,355,355 0,782,-501,361,361 0,850,-501,359,359 0,875,-501,342,342 0,885,-501,245.28,245.28
all malletb mallet-b W x/2 8 -200,895,-401,7,7 178,901,-542,7,7
all feltb mallet-b K y/2 7 178,883,-542,15,15 178,906,-542,24,24 178,928,-542,14,14
all pedestalb drum-b K y/2 3 0,104,-501,62,62 0,287,-501,68,68 0,331,-501,124,124
all spokeb0 drum-b W x/2 4 0,144,-501,18,18 405,97,-501,18,18
all forkb0 castor-b-1 K y/2 2 375,42,-501,11,11 405,101,-501,11,11
all wheelb0 wheel-b-1 K z/2 5 375,37,-514,37,37 375,37,-488,37,37
all spokeb1 drum-b W z/2 4 0,144,-501,18,18 -203,97,-151,18,18
all forkb1 castor-b-2 K y/2 2 -233,42,-151,11,11 -203,101,-151,11,11
all wheelb1 wheel-b-2 K z/2 5 -233,37,-164,37,37 -233,37,-138,37,37
all spokeb2 drum-b W z/2 4 -203,97,-852,18,18 0,144,-501,18,18
all forkb2 castor-b-3 K y/2 2 -233,42,-852,11,11 -203,101,-852,11,11
all wheelb2 wheel-b-3 K z/2 5 -233,37,-865,37,37 -233,37,-839,37,37
all pedal-armb pedal-b W x/2 4 -460,72,-501,14,14 -105,117,-501,14,14
all toeb pedal-b K x/8 5 -524,54,-501,14,40 -438,76,-501,14,55
50 screwb0 hoop-b K y/2 2 348,739,-501,5,5 351,833,-501,5,5
50 screwb1 hoop-b K y/2 2 281.538,739,-296.451,5,5 283.965,833,-294.687,5,5
50 screwb2 hoop-b K y/2 2 107.538,739,-170.032,5,5 108.465,833,-167.179,5,5
50 screwb3 hoop-b K y/2 2 -107.538,739,-170.032,5,5 -108.465,833,-167.179,5,5
50 screwb4 hoop-b K y/2 2 -281.538,739,-296.451,5,5 -283.965,833,-294.687,5,5
50 screwb5 hoop-b K y/2 2 -348,739,-501,5,5 -351,833,-501,5,5
50 screwb6 hoop-b K y/2 2 -281.538,739,-705.549,5,5 -283.965,833,-707.313,5,5
50 screwb7 hoop-b K y/2 2 -107.538,739,-831.968,5,5 -108.465,833,-834.821,5,5
50 screwb8 hoop-b K y/2 2 107.538,739,-831.968,5,5 108.465,833,-834.821,5,5
50 screwb9 hoop-b K y/2 2 281.538,739,-705.549,5,5 283.965,833,-707.313,5,5
100 screwb0 hoop-b K y/2 2 348,739,-501,5,5 351,833,-501,5,5
100 screwb1 hoop-b K y/2 2 246.073,739,-254.927,5,5 248.194,833,-252.806,5,5
100 screwb2 hoop-b K y/2 2 0,739,-153,5,5 0,833,-150,5,5
100 screwb3 hoop-b K y/2 2 -246.073,739,-254.927,5,5 -248.194,833,-252.806,5,5
100 screwb4 hoop-b K y/2 2 -348,739,-501,5,5 -351,833,-501,5,5
100 screwb5 hoop-b K y/2 2 -246.073,739,-747.073,5,5 -248.194,833,-749.194,5,5
100 screwb6 hoop-b K y/2 2 0,739,-849,5,5 0,833,-852,5,5
100 screwb7 hoop-b K y/2 2 246.073,739,-747.073,5,5 248.194,833,-749.194,5,5
200 screwb0 hoop-b K y/2 2 348,739,-501,5,5 351,833,-501,5,5
200 screwb1 hoop-b K y/2 2 107.538,739,-170.032,5,5 108.465,833,-167.179,5,5
200 screwb2 hoop-b K y/2 2 -281.538,739,-296.451,5,5 -283.965,833,-294.687,5,5
200 screwb3 hoop-b K y/2 2 -281.538,739,-705.549,5,5 -283.965,833,-707.313,5,5
200 screwb4 hoop-b K y/2 2 107.538,739,-831.968,5,5 108.465,833,-834.821,5,5
500 screwb0 hoop-b K y/2 2 348,739,-501,5,5 351,833,-501,5,5
500 screwb1 hoop-b K y/2 2 -174,739,-199.623,5,5 -175.5,833,-197.025,5,5
500 screwb2 hoop-b K y/2 2 -174,739,-802.377,5,5 -175.5,833,-804.975,5,5
"""
def draw(a,s):
    plates(Kit("used-timpani-pair",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-timpani-pair",None,m),s,M,PLATES)
