"""🔮️ Independent oracle of the launcher: reads the quoting of the macOS terminal script with shlex, the redirect page with html.parser and validates the shared events with jsonschema when present."""
import html.parser
import json
import shlex
import sys

schema = json.load(open(sys.argv[1], encoding="utf-8"))
fixture = json.load(open(sys.argv[2], encoding="utf-8"))
page = open(sys.argv[3], encoding="utf-8").read()


class Script(html.parser.HTMLParser):
    inside = False
    body = ""

    def handle_starttag(self, tag, attrs):
        self.inside = tag == "script"

    def handle_endtag(self, tag):
        self.inside = False

    def handle_data(self, data):
        if self.inside:
            self.body += data


parser = Script()
parser.feed(page)
words = {}
for row in fixture["terminals"]:
    if "words" in row:
        lines = row["expected"]["file"]["content"].splitlines()
        enter = shlex.split(next(line for line in lines if line.startswith("cd ")))
        run = shlex.split(next(line for line in lines if line.startswith("exec ")))
        words[row["name"]] = [enter[1], run[1]]
try:
    import jsonschema

    validator = jsonschema.Draft202012Validator({"$ref": "#/$defs/event", "$defs": schema["$defs"]})
    events = [validator.is_valid(event) for event in fixture["events"]]
except ImportError:
    events = None
print(json.dumps({"words": words, "location": json.loads(parser.body.removeprefix("location.replace(").removesuffix(");")), "events": events}))
