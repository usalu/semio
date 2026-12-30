"""📋️ The two anchors the CopyDocumentArchive port missed in the guest's original command decoder: tag 52 reads an archive and its parent pages like tag 32: copy-archive-original-decode.py <tree>..."""
import sys
F = "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧩️command-decode/🎟️original/🦀️.rs"
EDITS = [("32|43=>if i==0{Archive}else{Finish}", "32|43|52=>if i==0{Archive}else{Finish}"), ("if self.tag == Some(32) && stage <= 1 {", "if matches!(self.tag, Some(32 | 52)) && stage <= 1 {")]
done = {}
for tree in ([] if "--law-only" in sys.argv else sys.argv[1:]):
    text = open(f"{tree}/{F}", encoding="utf-8").read()
    for old, new in EDITS:
        assert text.count(old) == 1, (tree, text.count(old), old)
        text = text.replace(old, new)
    done[tree] = text
for tree, text in done.items():
    open(f"{tree}/{F}", "w", encoding="utf-8").write(text)
    print("done", tree)

TEST = F.replace("🎟️original/🦀️.rs", "🎟️original/🧪️tests/🦀️.rs")
LAWS = [
 ("AppCommand::MergeDocumentArchive{seq:16,archive:DocumentArchivePack::default()},\n", "AppCommand::MergeDocumentArchive{seq:16,archive:DocumentArchivePack::default()},AppCommand::CopyDocumentArchive{seq:35,archive:DocumentArchivePack{parent_pack:vec![1;3],parent_spr:vec![2;5],members:vec![OwnedDocumentMemberPackEntry{ordinal:7,envelope_pack:vec![3;11],..Default::default()}]}},\n"),
 ("        let command = AppCommand::LoadDocumentArchive { seq: 15, archive };\n", "        for command in [AppCommand::LoadDocumentArchive { seq: 15, archive: archive.clone() }, AppCommand::CopyDocumentArchive { seq: 15, archive }] {\n"),
 ('        let AppCommand::LoadDocumentArchive { archive, .. } = owner.original_command().unwrap() else { panic!("wrong command") };\n', '        let archive = match (&command, owner.original_command().unwrap()) {\n            (AppCommand::LoadDocumentArchive { .. }, AppCommand::LoadDocumentArchive { archive, .. }) | (AppCommand::CopyDocumentArchive { .. }, AppCommand::CopyDocumentArchive { archive, .. }) => archive,\n            _ => panic!("the decoded command is not the encoded one"),\n        };\n'),
 ("        caller.retire(stock);\n    }\n}", "        caller.retire(stock);\n        }\n    }\n}"),
]
for tree in [a for a in sys.argv[1:] if a != "--law-only"] + ["/Users/ueli/Documents/semio"]:
    text = open(f"{tree}/{TEST}", encoding="utf-8").read()
    for old, new in LAWS:
        assert text.count(old) == 1, (tree, text.count(old), old)
        text = text.replace(old, new)
    open(f"{tree}/{TEST}", "w", encoding="utf-8").write(text)
    print("law written", tree)
