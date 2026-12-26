import json,sys,re,glob,collections
names={}
for l in open('/private/tmp/p6/diagnose-x/function-names-03-21.txt',encoding='utf-8',errors='replace'):
    m=re.match(r'(\d+)\s+(?:→\s*)?(.*)',l)
    if m: names[int(m[1])]=m[2].strip()
def short(s):
    s=re.sub(r'semio_[a-z0-9_]*?(?=::)|semio_s_artifact[a-z0-9_]*|\[[0-9a-f]{16}\]','',s);d=0;o=''
    for c in s:
        if c=='<':d+=1
        if d<=1:o+=c
        if c=='>':d-=1
    return o[:150]
for f in sorted(glob.glob(sys.argv[1])):
    p=json.load(open(f));by={n['id']:n for n in p['nodes']};par={c:n['id'] for n in p['nodes'] for c in n.get('children',[])}
    def nm(n):
        fn=n['callFrame']['functionName'];m=re.match(r'wasm-function\[(\d+)\]',fn)
        url=n['callFrame']['url']
        if m and 'engine' in url: return 'ENGINE#'+m[1]
        if m: return short(names.get(int(m[1]),'#'+m[1]))
        return fn
    seq=list(zip(p['samples'],p['timeDeltas'][1:]+[0]));tm=collections.Counter()
    for s,d in seq:tm[s]+=d
    tot=sum(tm.values());busy=sum(d for s,d in tm.items() if by[s]['callFrame']['functionName'] not in('(idle)','(program)'))
    print('\n##',f,'total %.1f busy %.1f'%(tot/1e6,busy/1e6))
    if busy<1.5e6: continue
    cats=[('hash',('sha256','ContentHash','digest')),('deflate/png',('deflate','png_','adler','crc32','inflate')),('text/base64',('base64','print_op','print_ops_log','print_document','OpText','__dsl_to_record','to_named_record','text::')),('binary encode',('encode_history','encode_op','SprWriter','PagedList','PagedBytes','::pack','encode_')),('host lift/lower (bytes crossing wasm)',('_liftFlat','_lowerFlat','readValuesAndReset','listValue','_lowerImport')),('pixels: filter',('apply_filter','::filter','filtered_pixels')),('render/publish scene',('render_dirty_surfaces','render_raster_body','publish_raster_scene','encode_png','renderFrame')),('decode/receive of own output',('native_decoding','OriginalDecodeState','NativeReceiving')),('copy/alloc',('memcpy','memmove','dlmalloc','::clone','retained_clone'))]
    excl=collections.Counter()
    for s,d in tm.items():
        if by[s]['callFrame']['functionName'] in('(idle)','(program)'):continue
        chain=[];c=s
        while c is not None:chain.append(nm(by[c]));c=par.get(c)
        cat=None
        for frame in chain:
            for name,keys in cats:
                if any(k in frame for k in keys):cat=name;break
            if cat:break
        excl[cat or 'other (framework bookkeeping, glue)']+=d
    for k,v in excl.most_common():print('  %6.2f s  %s'%(v/1e6,k))
    selfn=collections.Counter()
    for s,d in tm.items():selfn[nm(by[s])]+=d
    print('  self:',[(k[:90],round(v/1e6,2)) for k,v in selfn.most_common(16) if k not in('(idle)','(program)')])
