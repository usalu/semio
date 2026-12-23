# 🧭️ Counts, over the 100 editors, the declared view, shell and interaction actions that only the app scope owns: the ones
# the view session refused while it addressed them with window kind "*". Framework-reserved verbs are left out, they had
# their own way through. Also lists apps that declare an action but no window kind: python3 count-view-actions.py
import json, os, glob, collections
T = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.join(T, *['..'] * 7)
reserved = {'interactionSelect', 'interactionHover', 'clearSelection', 'selectAll', 'setSelectionMode', 'setInteractionGranularity', 'setActiveTool', 'setActiveUtility', 'setHistoryCommandFilter', 'noteShellCommand', 'hostEvent', 'cancelTypedOperation', 'recordTutorial'}
affected, windowless = collections.defaultdict(set), []
for row in json.load(open(os.path.join(T, 'editor-roster.json')))['artifactKinds']:
    for app in json.load(open(os.path.join(ROOT, row['descriptor'])))['manifest']['apps']:
        if app['id'] not in row['editorAppIds']:
            continue
        owned = {action['id'] for kind in app['windowKinds'] for action in kind.get('actions', [])}
        for action in app.get('actions', []):
            if action.get('kind') in ('view', 'shell', 'interaction') and action['id'] not in owned | reserved:
                affected[row['artifactKind']].add(action['id'])
        if app.get('actions') and not app['windowKinds']:
            windowless.append(app['id'])
print('editors', len(affected), 'distinct kind/action pairs', sum(map(len, affected.values())), 'apps without window kind', windowless)
for action, count in collections.Counter(a for actions in affected.values() for a in actions).most_common(12):
    print(f'  {action}: {count} editors')
