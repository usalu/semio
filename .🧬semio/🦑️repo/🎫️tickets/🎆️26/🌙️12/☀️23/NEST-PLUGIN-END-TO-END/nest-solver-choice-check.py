from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

plugin = Path('✏️s/🔌️plugins/🪺️nest')
fixture_path = next(plugin.rglob('solver-choices.json'))
fixture = json.loads(fixture_path.read_text())
source = (fixture_path.parents[2] / '🦀️.rs').read_text()
start = source.index('            out.push(rule_choice("linearEnabled"')
choices = source[start:source.index('            if let Some(linear)', start)]
program = r'''
struct Rules { linear: Option<()>, part_in_hole: bool, common_line: bool, guillotine: bool }
fn rule_choice<const N: usize>(id: &'static str, caption: &str, value: &str, choices: [(&str, &str); N]) -> Result<String, ()> {
    Ok([id, caption, value].into_iter().chain(choices.into_iter().flat_map(|(id, title)| [id, title])).collect::<Vec<_>>().join("\t"))
}
fn inspect(enabled: bool, german: bool) -> Result<Vec<String>, ()> {
    let rules = Rules {
        linear: enabled.then_some(()), part_in_hole: enabled, common_line: enabled, guillotine: enabled,
    };
    let say = |english: &'static str, german_title: &'static str| if german { german_title } else { english };
    let mut out = Vec::new();
    RULE_CHOICES
    Ok(out)
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    for row in inspect(args[0] == "true", args[1] == "de").unwrap() {
        println!("{row}");
    }
}
'''
generated = Path(__file__).parent / '🗑️generated'
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch, sqlite3.connect(':memory:') as oracle:
    path = Path(scratch)
    check = path / 'test.rs'
    check.write_text(program.replace('RULE_CHOICES', choices))
    binary = path / 'test'
    subprocess.run(['rustup', 'run', 'stable', 'rustc', '--edition', '2021', str(check), '-o', str(binary)], check=True)
    for locale, column in [('en', 1), ('de', 2)]:
        for enabled in (False, True):
            value = oracle.execute("select case when ? then 'true' else 'false' end", (enabled,)).fetchone()[0]
            actual = subprocess.check_output([str(binary), value, locale], text=True).splitlines()
            expected = [
                '\t'.join([row['field'], row[locale], value, *(cell for option in row['choices'] for cell in (option[0], option[column]))])
                for row in fixture
            ]
            assert actual == expected, (locale, enabled, actual)
print('16 localized solver control cases match the fixture and SQLite token reference')
