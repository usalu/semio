import re,sys,pathlib,collections
root=pathlib.Path(sys.argv[1])/'✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
asm=(root/'🔌️app-assembly/🦀️.rs').read_text()
chain=asm[asm.index('pub fn create_raster_app'):asm.index('#[cfg(test)]')]
tables={}
for f in root.parent.rglob('*.rs'):
    s=f.read_text()
    for m in re.finditer(r'(?:const|static) (\w+(?:_COMMANDS|_TOOL_DEFINITIONS|_DESCRIPTIONS))\b[^=]*=\s*&?\[(.*?)\n\];',s,re.S):
        tables[m[1]]=re.findall(r'^\s*\(\s*"([^"]+)"',m[2],re.M)
def ids(pat): return re.findall(pat,chain)
cmds=ids(r'\.command\((?:raster_internal_command|semio_plugin::CommandDefinition::\w+)\(\s*"(\w+)"')+ids(r'\.shell_command\("(\w+)"')+ids(r'\.mutation_command\("(\w+)"')+ids(r'\.view_command\("(\w+)"')
cls=ids(r'\.action_interactive_job\("(\w+)"')
folded=[]
for t in re.findall(r'(\w+)\.iter\(\)\.fold',chain):
    print('table',t,len(tables.get(t,[])))
    if t not in ('RASTER_TOOL_DEFINITIONS','RASTER_LAYER_COMMAND_DESCRIPTIONS'): folded+=tables[t]
cmds+=folded; cls+=folded
print('commands',len(cmds))
print('dup cmds',[k for k,v in collections.Counter(cmds).items() if v>1])
print('unclassified',sorted(set(cmds)-set(cls)))
print('classified unknown',sorted(set(cls)-set(cmds)))
refs=ids(r'\.(?:action_describe|action_use_when|action_destructive|action_audience|command_args)\("(\w+)"')+tables.get('RASTER_LAYER_COMMAND_DESCRIPTIONS',[])
print('described unknown',sorted(set(refs)-set(cmds)))
kb=ids(r'\.keybinding(?:_with_args)?\("[^"]*",\s*"(\w+)"')
print('kb unknown',sorted(set(kb)-set(cmds)))
pathlib.Path(sys.argv[2]).write_text('\n'.join(cmds))
# arg ids
for m in re.finditer(r'\.command_args\((?:"(\w+)"|\*id),\s*',chain): pass
mode=(root/'🎭️modes/✏️edit/🦀️.rs').read_text()
tools=re.findall(r'"(\w+)"',re.search(r'RASTER_TOOLS:[^=]*=\s*\[(.*?)\]',mode,re.S)[1])
td=tables['RASTER_TOOL_DEFINITIONS']
print('tools',len(tools),len(td),set(tools)^set(td),[k for k,v in collections.Counter(td).items() if v>1])
