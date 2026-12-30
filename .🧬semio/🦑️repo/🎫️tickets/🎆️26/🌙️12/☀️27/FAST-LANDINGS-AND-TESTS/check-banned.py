"""🚫️ Names every banned test a run script would start: named itself, or inside a folder, a suite, a pattern or beside a named data file. Usage: python3 -I check-banned.py <script>...
Reads shell assignments (`L='…'`) and quoted or plain words. Exit 0: none, 1: at least one, 2: a word it cannot read. It cannot see what a script computes while it runs."""
import fnmatch,glob,json,os,re,shlex,subprocess,sys
R='/Users/ueli/Documents/semio/';TOP='🧰️framework';TYPECHECK=re.compile(r'\s*(?:\w+=\S*\s+)*(?:nice\s+)?repo\s+(?:stage\s+)?typecheck\s')

def banned_rows(text):
    return sorted(set(re.findall(r'`([^`\n]*🧪️tests[^`\n]*)`',text)))
def repo_files():
    return subprocess.run(['git','-c','core.fsmonitor=false','-c','core.quotepath=off','ls-files','--',TOP],cwd=R,capture_output=True,text=True,check=True).stdout.split('\n')
def real_paths(rows,files):
    out={}
    for row in rows:
        row=row.strip('…/');folder=not re.search(r'\.\w+$',row)
        for p in files:
            if (('/'+row+'/' in '/'+p) if folder else ('/'+p).endswith('/'+row)):out.setdefault(p,row)
    return out,[r for r in rows if r.strip('…/') not in out.values()]
def suites(files):
    out={}
    for table in files:
        if not table.endswith('🗂️suites/🔣️.json') or '🧪️tests' in table:continue
        try:rows=json.load(open(R+table,encoding='utf8')).get('suites',[])
        except (OSError,ValueError):continue
        base=os.path.dirname(os.path.dirname(table))
        for s in rows if isinstance(rows,list) else []:
            if isinstance(s,dict) and s.get('id'):out.setdefault(s['id'],[]).extend(os.path.normpath(base+'/'+x) for k in('files','trees') for x in s.get(k,[]))
    return out
def words(text):
    known={}
    fill=lambda s:re.sub(r'\$\{?(\w+)\}?',lambda m:known.get(m[1],m[0]),s)
    for line in re.split(r'\n|;|&&|\|\|?',text.replace('\\\n',' ')):
        if TYPECHECK.match(line):continue
        try:parts=shlex.split(line,comments=True)
        except ValueError:parts=re.findall(r'''[^\s'"]+''',line)
        for word in parts:
            m=re.match(r'(\w+)=(.*)$',word,re.S)
            if m and not m[2].startswith('('):
                known[m[1]]=fill(m[2]);continue
            for piece in re.split(r'[;,()\[\]\s]+',fill(word)):
                if piece:yield piece.strip('\'"')
def hits(text,ban,tables):
    found,unread=[],[]
    for w in dict.fromkeys(words(text)):
        if w in tables:
            found+=[(p,'suite '+w) for p in ban if any(p==x or p.startswith(x+'/') for x in tables[w])];continue
        p=w.split('=',1)[1] if w.startswith('--') and '=' in w else w
        if TOP not in p:
            if '$' in p and re.search(r'🧪|🟦|/🏗|🔨',p):unread.append(w)
            elif p in tables:found+=[(b,'suite '+p) for b in ban if any(b==x or b.startswith(x+'/') for x in tables[p])]
            continue
        p=p[p.index(TOP):].split('#')[0].rstrip('/')
        if '$' in p:unread.append(w);continue
        if re.search(r'[*?]|\[[^\]]+\]|\{.*,.*\}',p):
            found+=[(b,'pattern '+p) for b in ban if fnmatch.fnmatch(b,p) or fnmatch.fnmatch(b,p.replace('**/','')) or fnmatch.fnmatch(b,p+'/*')];continue
        if p in ban:found.append((p,'named'));continue
        if not re.search(r'\.\w+$',p):found+=[(b,'folder '+p) for b in ban if b.startswith(p+'/')];continue
        if '🧪️tests/' in p and not re.search(r'\.(ts|tsx|mts|rs|py|mjs)$',p):
            folder=p[:p.rindex('🧪️tests/')+len('🧪️tests')]
            found+=[(b,'the folder beside '+p) for b in ban if b.startswith(folder+'/')]
    return found,unread

def main(scripts):
    text=open(glob.glob(R+'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE*/banned-tests.md')[0],encoding='utf8').read()
    files=repo_files();rows=banned_rows(text);ban,lost=real_paths(rows,files);tables=suites(files);bad=odd=0
    for row in lost:print('ROW WITHOUT A FILE',row)
    for f in scripts:
        found,unread=hits(open(f,encoding='utf8').read(),ban,tables)
        for p,why in found:print('BANNED',os.path.basename(f),'|',why[-150:],'| not to run:',p[-110:])
        for w in unread:print('CANNOT READ',os.path.basename(f),'|',w[:200])
        bad+=len(found);odd+=len(unread)
    print('entries in the list',len(rows),'| files behind them',len(ban),'| suites known',len(tables),'| hits',bad,'| unreadable',odd)
    return 1 if bad else 2 if odd else 0
if __name__=='__main__':sys.exit(main(sys.argv[1:]))
