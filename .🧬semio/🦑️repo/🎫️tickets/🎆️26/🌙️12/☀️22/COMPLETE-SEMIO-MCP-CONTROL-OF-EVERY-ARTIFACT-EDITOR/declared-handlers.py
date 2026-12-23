"""🧭️ Static law over the sources: every action id a plugin declares is named by a match arm, a command row or a command-name table of the same plugin. Run from the repository root; prints the unhandled declarations per plugin and exits 1 if any."""
import os, re, sys, collections

ROOT = '✏️s/🔌️plugins'
RESERVED = {'undo', 'redo', 'copy', 'cut', 'paste', 'selectAll', 'clearSelection', 'interactionSelect', 'interactionHover', 'setSelectionMode', 'setInteractionGranularity', 'setActiveTool', 'setActiveUtility', 'commitCheckpoint', 'createAlternative', 'switchAlternative', 'checkoutCheckpoint', 'revertToCommand', 'setHistoryCommandFilter', 'noteShellCommand', 'recordTutorial', 'startIntroduction', 'startTutorial', 'focusWindow'}
DECLARE = re.compile(r'(?:(?:ActionDefinition|CommandDefinition)::\w+|\.(?:mutation_command|app_command|shell_command|command|view_action|action)|(?<![.\w])(?!row_action|icon_action|expect_command)\w+_(?:action|command)!?)\(\s*("[A-Za-z][\w.-]*"|[A-Z][A-Z0-9_]+)(?!\w)')
ROW_ACTION = re.compile(r'(?<![.\w])row_action\(\s*"[^"]*"\s*,\s*[^,\n]+(?:\([^()\n]*\))?\s*,\s*("[A-Za-z][\w.-]*"|[A-Z][A-Z0-9_]+)(?!\w)')
CONST = re.compile(r'const\s+([A-Z][A-Z0-9_]+)\s*:\s*&(?:\'static\s+)?str\s*=\s*"([^"]+)"')
ARM = re.compile(r'(?:"([^"\n]+)"|\b([A-Z][A-Z0-9_]{2,}))\s*(?:\)\s*)?(?==>|\|(?!\|)|\bif\b[^\n]*=>)')
ROW = re.compile(r'=>\s*"([^"\n]+)"')

def sources(plugin):
    for directory, folders, files in os.walk(os.path.join(ROOT, plugin)):
        folders[:] = [f for f in folders if f not in ('target', 'node_modules', '🗑️generated') and '🧪️' not in f]
        for name in files:
            if name.endswith('.rs'):
                path = os.path.join(directory, name)
                yield path, open(path, errors='ignore').read()

EQUALS = re.compile(r'==\s*(?:"([^"\n]+)"|(?:\w+::)*([A-Z][A-Z0-9_]{2,}))')

def scope(path):
    parts = path.split(os.sep)
    return parts[4] if len(parts) > 4 and parts[3] == '🗿️artifacts' else None

violations = collections.defaultdict(dict)
for plugin in sorted(os.listdir(ROOT)):
    files = [(path, text) for path, text in sources(plugin) if '🏭️bridge' not in path]
    consts = collections.defaultdict(set)
    for _, text in files:
        for name, value in CONST.findall(text):
            consts[name].add(value)
    shared, scoped = set(), collections.defaultdict(set)
    for path, text in files:
        local = dict(CONST.findall(text))
        named = lambda name: {local[name]} if name in local else consts.get(name, set())
        found = set(ROW.findall(text))
        for literal, name in ARM.findall(text) + EQUALS.findall(text):
            found |= {literal} if literal else named(name)
        for block in re.findall(r'(?:_commands!|commands!)\s*[\({\[](.*?)^\s*[\)}\]];', text, re.S | re.M):
            found |= set(re.findall(r'"([^"\n]+)"', block))
        (shared if scope(path) is None else scoped[scope(path)]).update(found)
    everything = shared.union(*scoped.values())
    for path, text in files:
        local = dict(CONST.findall(text))
        handled = everything if scope(path) is None else shared | scoped[scope(path)]
        for token in DECLARE.findall(text) + ROW_ACTION.findall(text):
            actions = {token[1:-1]} if token.startswith('"') else ({local[token]} if token in local else consts.get(token, set()))
            if actions and not actions & (handled | RESERVED):
                violations[plugin].setdefault(sorted(actions)[0], path)
for plugin, actions in violations.items():
    print(f'{plugin}: {len(actions)}')
    for action, path in sorted(actions.items()):
        print(f'  {action}  {path}')
sys.exit(1 if violations else 0)
