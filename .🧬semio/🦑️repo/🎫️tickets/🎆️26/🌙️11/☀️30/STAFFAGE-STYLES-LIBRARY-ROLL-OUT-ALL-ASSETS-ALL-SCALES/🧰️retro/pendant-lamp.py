"""💡 Cord-hung enamel dome with a brass lampholder and a visible glass bulb tip."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-58-study"
def pendant(s,shade,bulb,rings):
    f=Fig("pendant-lamp","🔌️appliances/pendant-lamp",s,pen={50:.004,100:.003,200:.002,500:.0015}[s])
    f.turned("ceiling-rose","rose",[(0,0),(0,.049),(.004,.050),(.014,.047),(.024,.024),(.024,0)],"cream","rose-polymer",1.14)
    f.turned("cord-grip","rose",[(.021,0),(.021,.012),(.030,.010),(.030,0)],"burnt-orange-flat","rose-polymer",1.16)
    f.turned("textile-cord","cord",[(.004,0),(.004,.0033),(.603,.0033),(.603,0)],"brown-black","textile-cord",1.07)
    f.turned("brass-collar","holder",[(0,0),(0,.011),(.005,.017),(.027,.018),(.032,.014),(.032,0)],"mustard-flat","brass-lacquered",1.18)
    f.turned("socket","holder",[(.031,0),(.031,.017),(.044,.0212),(.087,.0212),(.096,.018),(.096,0)],"mustard-flat","brass-lacquered",1.09)
    f.turned("enamel-bell","shade",shade,"teal-flat","enamel-white",1.12)
    f.turned("rolled-edge","shade",[(.134,.129),(.135,.133),(.139,.133),(.138,.129)],"burnt-orange-flat","enamel-white",1.15)
    for i,depth in enumerate(rings):f.turned("collar-groove-"+str(i),"holder",[(depth,.016),(depth,.0185),(depth+.0015,.0185),(depth+.0015,.016)],"burnt-orange-flat","brass-lacquered",1.20)
    f.turned("clear-bulb","bulb",bulb,"cream","bulb-glass",1.10)
    for shape in f.views["plan"]:
        if shape["id"]=="enamel-bell":shape["z"]=1.24
        if shape["id"]=="ceiling-rose":shape["z"]=1.26
    ch=decisions(("Pendant dome, textile drop and brass lampholder.","Pendelschirm, Textilkabel und Messingfassung."),("The cream bulb tip shows below the orange rolled edge of the teal shade.","Die cremefarbene Lampenspitze ist unter dem orangen Bördelrand des türkisen Schirms sichtbar."),(f"{len(rings)} grooves on the collar.",f"{len(rings)} Rillen am Kragen."),("Textile fibres are omitted.","Einzelne Textilfasern entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Enamel pendant lamp.","de":"Emaille-Pendelleuchte."} if s==50 else None)
if __name__=="__main__":
    pendant(50,[(0,.017),(.008,.028),(.023,.055),(.045,.081),(.074,.106),(.108,.123),(.135,.132),(.138,.128),(.110,.119),(.077,.102),(.048,.077),(.026,.052),(.011,.026),(.004,.017)],[(.0245,0),(.0245,.012),(.037,.013),(.055,.024),(.070,.030),(.086,.026),(.098,.014),(.105,0)],[.009,.014,.019,.024])
    pendant(100,[(0,.017),(.013,.037),(.040,.075),(.076,.107),(.111,.126),(.135,.132),(.138,.128),(.109,.119),(.078,.102),(.043,.070),(.015,.033),(.004,.017)],[(.0245,0),(.0245,.012),(.038,.013),(.058,.026),(.073,.030),(.094,.019),(.105,0)],[.011,.019,.024])
    pendant(200,[(0,.017),(.022,.052),(.065,.098),(.109,.125),(.135,.132),(.138,.128),(.107,.118),(.066,.093),(.024,.047),(.004,.017)],[(.0245,0),(.0245,.012),(.042,.015),(.070,.030),(.091,.022),(.105,0)],[.014,.022])
    pendant(500,[(0,.017),(.028,.057),(.073,.103),(.135,.132),(.138,.128),(.073,.097),(.028,.051),(.004,.017)],[(.0245,0),(.0245,.012),(.047,.018),(.071,.030),(.092,.021),(.105,0)],[])
