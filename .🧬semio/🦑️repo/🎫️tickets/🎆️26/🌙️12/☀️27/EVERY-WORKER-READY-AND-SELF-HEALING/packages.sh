#!/bin/zsh
# Makes the code packages of one machine out of its bring lists, by area; tickets are left to change-sets, guarded files are left out by bring-package.py. Usage: packages.sh <m02>
cd "${0:A:h}"; m=$1; X=(--without 🎫️tickets --without 🤝️shared-worktree --without 🚧️blockers --without 📕️norm)
p() { python3 -I bring-package.py $m "$@" $X | cut -c1-330; }
for l in $(python3 -I - $m <<'P'
import json,os,sys,collections
m=sys.argv[1];U=os.path.expanduser(f'~/.local/share/semio/unsealed-2026-12-29/bring-{m}/');c=collections.Counter()
for k in 'ab':
    for e in json.load(open(U+k+'.json')):
        q=e['path'].split('/')
        if e['path'].startswith('✏️s/🔌️plugins/') and '📕️norm' not in e['path']: c[q[2]]+=1
print('\n'.join(x for x,n in c.items() if n>=20))
P
); do n=$(python3 -I -c "import sys,re;print(re.sub(r'[^a-z0-9]','',sys.argv[1].lower()))" "$l"); p plugin-$n "✏️s/🔌️plugins/$l/"; X+=(--without "✏️s/🔌️plugins/$l/"); done
p plugins-rest '✏️s/'
p os-renderer '💻️os/🔨️modules/📺️renderer/'
p os-plugin '💻️os/🔨️modules/🔌️plugin/'
p os-rest '💻️os/' --without '📺️renderer/' --without '🔨️modules/🔌️plugin/'
p framework '🧰️framework/🔨️modules/'
p repo-library '🦑️repo/🔨️modules/📚️library/'
p products '🏢️semio-tech/' '🎓️teaching/' '🌎️hub/' '🧰️framework/🛍️products/📚️course/'
