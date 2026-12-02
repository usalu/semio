"""🖋️ Paired steel angles and alternating diagonals form an open riveted girder between two shored bearers."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['steel-painted', 'steel-bare', 'steel-cut', 'softwood-weathered', 'polyester']
NOTES=text(*["Paired steel angles and alternating diagonals form an open riveted girder between two shored bearers.","Doppelte Winkel und wechselnde Diagonalen bilden einen offenen Nietträger zwischen zwei abgestrebten Lagern."])
DECISIONS=bilingual_decisions([["Gusset corners, snap rivets and a cut cleat.","Knotenbleche, Rundniete und ein gekapptes Anschlussstück."],["Open triangulation between paired chords.","Offene Dreiecke zwischen Doppelgurten."],["Props and slings remain independent.","Stützen und Schlingen bleiben unabhängig."],["Long open truss above timber seats.","Langes offenes Fachwerk über Holzlagern."]],["Paired steel angles and alternating diagonals form an open riveted girder between two shored bearers.","Doppelte Winkel und wechselnde Diagonalen bilden einen offenen Nietträger zwischen zwei abgestrebten Lagern."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all angle146-1 girder W y/12 0 5120,122,-49,5120,25 5120,170,-49,5120,25
50/100 lip146-1 girder D y/12 0 5120,116,-49,5120,34 5120,126,-49,5120,34
all angle1094-1 girder W y/12 0 5120,1070,-49,5120,25 5120,1118,-49,5120,25
50/100 lip1094-1 girder D y/12 0 5120,1064,-49,5120,34 5120,1074,-49,5120,34
all diagonal0-1 girder W x/8 0 120,160,-49,24,24 1120,1083,-49,24,24
all post0-1 girder L y/8 0 1120,148,-49,20,20 1120,1094,-49,20,20
all diagonal1-1 girder W x/8 0 1120,1083,-49,24,24 2120,160,-49,24,24
all post1-1 girder L y/8 0 2120,148,-49,20,20 2120,1094,-49,20,20
all diagonal2-1 girder W x/8 0 2120,160,-49,24,24 3120,1083,-49,24,24
all post2-1 girder L y/8 0 3120,148,-49,20,20 3120,1094,-49,20,20
all diagonal3-1 girder W x/8 0 3120,1083,-49,24,24 4120,160,-49,24,24
all post3-1 girder L y/8 0 4120,148,-49,20,20 4120,1094,-49,20,20
all diagonal4-1 girder W x/8 0 4120,160,-49,24,24 5120,1083,-49,24,24
all post4-1 girder L y/8 0 5120,148,-49,20,20 5120,1094,-49,20,20
all diagonal5-1 girder W x/8 0 5120,1083,-49,24,24 6120,160,-49,24,24
all post5-1 girder L y/8 0 6120,148,-49,20,20 6120,1094,-49,20,20
all diagonal6-1 girder W x/8 0 6120,160,-49,24,24 7120,1083,-49,24,24
all post6-1 girder L y/8 0 7120,148,-49,20,20 7120,1094,-49,20,20
all diagonal7-1 girder W x/8 0 7120,1083,-49,24,24 8120,160,-49,24,24
all post7-1 girder L y/8 0 8120,148,-49,20,20 8120,1094,-49,20,20
all diagonal8-1 girder W x/8 0 8120,160,-49,24,24 9120,1083,-49,24,24
all post8-1 girder L y/8 0 9120,148,-49,20,20 9120,1094,-49,20,20
all diagonal9-1 girder W x/8 0 9120,1083,-49,24,24 10120,160,-49,24,24
all angle146-99 girder W y/12 0 5120,122,49,5120,25 5120,170,49,5120,25
50/100 lip146-99 girder D y/12 0 5120,116,49,5120,34 5120,126,49,5120,34
all angle1094-99 girder W y/12 0 5120,1070,49,5120,25 5120,1118,49,5120,25
50/100 lip1094-99 girder D y/12 0 5120,1064,49,5120,34 5120,1074,49,5120,34
all diagonal0-99 girder W x/8 0 120,160,49,24,24 1120,1083,49,24,24
all post0-99 girder L y/8 0 1120,148,49,20,20 1120,1094,49,20,20
all diagonal1-99 girder W x/8 0 1120,1083,49,24,24 2120,160,49,24,24
all post1-99 girder L y/8 0 2120,148,49,20,20 2120,1094,49,20,20
all diagonal2-99 girder W x/8 0 2120,160,49,24,24 3120,1083,49,24,24
all post2-99 girder L y/8 0 3120,148,49,20,20 3120,1094,49,20,20
all diagonal3-99 girder W x/8 0 3120,1083,49,24,24 4120,160,49,24,24
all post3-99 girder L y/8 0 4120,148,49,20,20 4120,1094,49,20,20
all diagonal4-99 girder W x/8 0 4120,160,49,24,24 5120,1083,49,24,24
all post4-99 girder L y/8 0 5120,148,49,20,20 5120,1094,49,20,20
all diagonal5-99 girder W x/8 0 5120,1083,49,24,24 6120,160,49,24,24
all post5-99 girder L y/8 0 6120,148,49,20,20 6120,1094,49,20,20
all diagonal6-99 girder W x/8 0 6120,160,49,24,24 7120,1083,49,24,24
all post6-99 girder L y/8 0 7120,148,49,20,20 7120,1094,49,20,20
all diagonal7-99 girder W x/8 0 7120,1083,49,24,24 8120,160,49,24,24
all post7-99 girder L y/8 0 8120,148,49,20,20 8120,1094,49,20,20
all diagonal8-99 girder W x/8 0 8120,160,49,24,24 9120,1083,49,24,24
all post8-99 girder L y/8 0 9120,148,49,20,20 9120,1094,49,20,20
all diagonal9-99 girder W x/8 0 9120,1083,49,24,24 10120,160,49,24,24
all gusset0-158 girder L y/12 0 120,125,66.5,84,5.5 120,191,66.5,84,5.5
50/100 rivet0-158-4 girder K z/2 1 74,158,70,12,12 74,158,79,11,11
50/100 rivet0-158-96 girder K z/2 1 166,158,70,12,12 166,158,79,11,11
all gusset0-1082 girder L y/12 0 120,1049,66.5,84,5.5 120,1115,66.5,84,5.5
50/100 rivet0-1082-4 girder K z/2 1 74,1082,70,12,12 74,1082,79,11,11
50/100 rivet0-1082-96 girder K z/2 1 166,1082,70,12,12 166,1082,79,11,11
all gusset1-158 girder L y/12 0 1120,125,66.5,84,5.5 1120,191,66.5,84,5.5
50/100 rivet1-158-4 girder K z/2 1 1074,158,70,12,12 1074,158,79,11,11
50/100 rivet1-158-96 girder K z/2 1 1166,158,70,12,12 1166,158,79,11,11
all gusset1-1082 girder L y/12 0 1120,1049,66.5,84,5.5 1120,1115,66.5,84,5.5
50/100 rivet1-1082-4 girder K z/2 1 1074,1082,70,12,12 1074,1082,79,11,11
50/100 rivet1-1082-96 girder K z/2 1 1166,1082,70,12,12 1166,1082,79,11,11
all gusset2-158 girder L y/12 0 2120,125,66.5,84,5.5 2120,191,66.5,84,5.5
50/100 rivet2-158-4 girder K z/2 1 2074,158,70,12,12 2074,158,79,11,11
50/100 rivet2-158-96 girder K z/2 1 2166,158,70,12,12 2166,158,79,11,11
all gusset2-1082 girder L y/12 0 2120,1049,66.5,84,5.5 2120,1115,66.5,84,5.5
50/100 rivet2-1082-4 girder K z/2 1 2074,1082,70,12,12 2074,1082,79,11,11
50/100 rivet2-1082-96 girder K z/2 1 2166,1082,70,12,12 2166,1082,79,11,11
all gusset3-158 girder L y/12 0 3120,125,66.5,84,5.5 3120,191,66.5,84,5.5
50/100 rivet3-158-4 girder K z/2 1 3074,158,70,12,12 3074,158,79,11,11
50/100 rivet3-158-96 girder K z/2 1 3166,158,70,12,12 3166,158,79,11,11
all gusset3-1082 girder L y/12 0 3120,1049,66.5,84,5.5 3120,1115,66.5,84,5.5
50/100 rivet3-1082-4 girder K z/2 1 3074,1082,70,12,12 3074,1082,79,11,11
50/100 rivet3-1082-96 girder K z/2 1 3166,1082,70,12,12 3166,1082,79,11,11
all gusset4-158 girder L y/12 0 4120,125,66.5,84,5.5 4120,191,66.5,84,5.5
50/100 rivet4-158-4 girder K z/2 1 4074,158,70,12,12 4074,158,79,11,11
50/100 rivet4-158-96 girder K z/2 1 4166,158,70,12,12 4166,158,79,11,11
all gusset4-1082 girder L y/12 0 4120,1049,66.5,84,5.5 4120,1115,66.5,84,5.5
50/100 rivet4-1082-4 girder K z/2 1 4074,1082,70,12,12 4074,1082,79,11,11
50/100 rivet4-1082-96 girder K z/2 1 4166,1082,70,12,12 4166,1082,79,11,11
all gusset5-158 girder L y/12 0 5120,125,66.5,84,5.5 5120,191,66.5,84,5.5
50/100 rivet5-158-4 girder K z/2 1 5074,158,70,12,12 5074,158,79,11,11
50/100 rivet5-158-96 girder K z/2 1 5166,158,70,12,12 5166,158,79,11,11
all gusset5-1082 girder L y/12 0 5120,1049,66.5,84,5.5 5120,1115,66.5,84,5.5
50/100 rivet5-1082-4 girder K z/2 1 5074,1082,70,12,12 5074,1082,79,11,11
50/100 rivet5-1082-96 girder K z/2 1 5166,1082,70,12,12 5166,1082,79,11,11
all gusset6-158 girder L y/12 0 6120,125,66.5,84,5.5 6120,191,66.5,84,5.5
50/100 rivet6-158-4 girder K z/2 1 6074,158,70,12,12 6074,158,79,11,11
50/100 rivet6-158-96 girder K z/2 1 6166,158,70,12,12 6166,158,79,11,11
all gusset6-1082 girder L y/12 0 6120,1049,66.5,84,5.5 6120,1115,66.5,84,5.5
50/100 rivet6-1082-4 girder K z/2 1 6074,1082,70,12,12 6074,1082,79,11,11
50/100 rivet6-1082-96 girder K z/2 1 6166,1082,70,12,12 6166,1082,79,11,11
all gusset7-158 girder L y/12 0 7120,125,66.5,84,5.5 7120,191,66.5,84,5.5
50/100 rivet7-158-4 girder K z/2 1 7074,158,70,12,12 7074,158,79,11,11
50/100 rivet7-158-96 girder K z/2 1 7166,158,70,12,12 7166,158,79,11,11
all gusset7-1082 girder L y/12 0 7120,1049,66.5,84,5.5 7120,1115,66.5,84,5.5
50/100 rivet7-1082-4 girder K z/2 1 7074,1082,70,12,12 7074,1082,79,11,11
50/100 rivet7-1082-96 girder K z/2 1 7166,1082,70,12,12 7166,1082,79,11,11
all gusset8-158 girder L y/12 0 8120,125,66.5,84,5.5 8120,191,66.5,84,5.5
50/100 rivet8-158-4 girder K z/2 1 8074,158,70,12,12 8074,158,79,11,11
50/100 rivet8-158-96 girder K z/2 1 8166,158,70,12,12 8166,158,79,11,11
all gusset8-1082 girder L y/12 0 8120,1049,66.5,84,5.5 8120,1115,66.5,84,5.5
50/100 rivet8-1082-4 girder K z/2 1 8074,1082,70,12,12 8074,1082,79,11,11
50/100 rivet8-1082-96 girder K z/2 1 8166,1082,70,12,12 8166,1082,79,11,11
all gusset9-158 girder L y/12 0 9120,125,66.5,84,5.5 9120,191,66.5,84,5.5
50/100 rivet9-158-4 girder K z/2 1 9074,158,70,12,12 9074,158,79,11,11
50/100 rivet9-158-96 girder K z/2 1 9166,158,70,12,12 9166,158,79,11,11
all gusset9-1082 girder L y/12 0 9120,1049,66.5,84,5.5 9120,1115,66.5,84,5.5
50/100 rivet9-1082-4 girder K z/2 1 9074,1082,70,12,12 9074,1082,79,11,11
50/100 rivet9-1082-96 girder K z/2 1 9166,1082,70,12,12 9166,1082,79,11,11
all gusset10-158 girder L y/12 0 10120,125,66.5,84,5.5 10120,191,66.5,84,5.5
50/100 rivet10-158-4 girder K z/2 1 10074,158,70,12,12 10074,158,79,11,11
50/100 rivet10-158-96 girder K z/2 1 10166,158,70,12,12 10166,158,79,11,11
all gusset10-1082 girder L y/12 0 10120,1049,66.5,84,5.5 10120,1115,66.5,84,5.5
50/100 rivet10-1082-4 girder K z/2 1 10074,1082,70,12,12 10074,1082,79,11,11
50/100 rivet10-1082-96 girder K z/2 1 10166,1082,70,12,12 10166,1082,79,11,11
all seata bearer-a L y/12 3 1120,0,0,100,358 1120,120,0,100,358
all seatb bearer-b L y/12 3 9120,0,0,100,358 9120,120,0,100,358
all prop1l prop-1l W y/10 3 2600,13,869,31,31 2600,1108,47.795,31,31
all prop1r prop-1r W y/10 3 2600,13,-869,31,31 2600,1108,-47.795,31,31
all prop2l prop-2l W y/10 3 7640,13,869,31,31 7640,1108,47.795,31,31
all prop2r prop-2r W y/10 3 7640,13,-869,31,31 7640,1108,-47.795,31,31
all slinga sling-a K x/3 4 3620,1135,-45,10,9 6020,1135,-45,10,9
all slingb sling-b K x/3 4 6620,1135,-45,10,9 9020,1135,-45,10,9
50/100 cleat girder D y/12 2 4419,1100,-18.5,36,42.5 4419,1181,-18.5,36,42.5
"""
def draw(a,s):
    plates(Kit("reclaimed-lattice-girder",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("reclaimed-lattice-girder",None,m),s,M,PLATES)
