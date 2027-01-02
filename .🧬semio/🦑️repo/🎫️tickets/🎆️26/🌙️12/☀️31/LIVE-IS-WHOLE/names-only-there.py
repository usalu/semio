"""🔤️ For one file of a stage and one secured own text: which names stand in the own text and not in the stage's, and whether any Rust or TypeScript file below the named folders on live knows them. Reads only. Usage, from the checkout root: python3 -I names-only-there.py <stage> <part of the path> <g1-mNN> <start of the sum> <folder>…"""
import glob,json,os,re,subprocess,sys
st,part,m,s,*F=sys.argv[1:];S=os.path.expanduser('~/.local/share/semio/');p=[x for x in json.load(open(S+st+'/stage.json',encoding='utf8'))['bases'] if part in x][0]
N=lambda t:set(re.findall(r'[A-Za-z_]\w{4,}',re.sub(r'//.*','',t)));own=next(open(f,encoding='utf8').read() for f in glob.glob(S+'own-texts-secured/'+m+'/'+s+'*') if re.search(r'/[0-9a-f]{64}$',f))
miss=sorted(N(own)-N(open(S+st+'/tree/'+p,encoding='utf8').read()));known=[x for x in miss if subprocess.run(['nice','-n','19','git','grep','-qw',x,'--',*[f+'/*.rs' for f in F],*[f+'/*.ts' for f in F]]).returncode==0]
print(p[-90:],m,'names only there:',len(miss),'| known on live:',known,'| unknown:',[x for x in miss if x not in known])
