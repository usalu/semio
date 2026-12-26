#!/usr/bin/env python3
"""🩺️ A failed guest turn carries what the guest printed (its panic line or failed allocation), not the trap alone."""
import argparse
import pathlib
import sys

CALL = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🏃️runtime/🎟️call/🦀️.rs"
EDITS = [
    ("fn with_guest_print(", "    Err(failure)=>Err(failure)\n   })();\n",
     "    Err(failure)=>Err(with_guest_print(failure,state.original_host.as_ref().map_or(&[][..],|host|host.diagnostics())))\n   })();\n"),
    ("fn with_guest_print(", "#[cfg(test)]\nmod original_retirement_export_law{",
     """/// 🩺️ How much of the guest's own output a failed turn carries: a panic line with its location fits well under it.
const GUEST_PRINT_TAIL_CHARS:usize=1024;
/// 🩺️ Appends the tail of what the guest printed to the failure's message, so a trap names its reason.
fn with_guest_print(mut failure:OriginalTurnFailure,printed:&[u8])->OriginalTurnFailure{
 let printed=String::from_utf8_lossy(printed);let printed=printed.trim();
 if printed.is_empty(){return failure}
 let tail=printed.char_indices().rev().nth(GUEST_PRINT_TAIL_CHARS-1).map_or(printed,|(index,_)|&printed[index..]);
 if let semio_framework_job::OriginalTurnPrimary::Value(error)=&mut failure.primary{error.message=format!("{} — the guest printed: {tail}",error.message).into();}
 failure
}

#[cfg(test)]
mod guest_print_law{
 use super::*;
 #[test]
 fn a_failed_turn_carries_the_tail_of_what_the_guest_printed(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🩺️guest-print.json")).unwrap();
  for row in fixture.as_array().unwrap(){
   let failure=OriginalTurnFailure{effects:Default::default(),primary:ValueError::literal(ValueRefusalKind::UnsupportedOwner,"the plugin trapped").into(),receipt_refusal:None,context_refusal:None,work_refusal:None};
   let printed=row["printed"].as_str().unwrap().repeat(row["times"].as_u64().unwrap()as usize);
   let message=with_guest_print(failure,printed.as_bytes()).primary.message().to_owned();
   assert!(message.starts_with("the plugin trapped"),"{message}");
   assert!(message.ends_with(row["ends"].as_str().unwrap()),"{message}");
   assert_eq!(message.chars().count(),row["characters"].as_u64().unwrap()as usize,"{message}");
  }
 }
}

#[cfg(test)]
mod original_retirement_export_law{"""),
]


def main():
    arguments = argparse.ArgumentParser()
    arguments.add_argument("--root", required=True, type=pathlib.Path)
    arguments.add_argument("--check", action="store_true")
    options = arguments.parse_args()
    path = options.root / CALL
    source = path.read_text(encoding="utf-8")
    if EDITS[0][0] in source:
        print("applied already")
        return
    for _, anchor, text in EDITS:
        if source.count(anchor) != 1:
            sys.exit(f"anchor found {source.count(anchor)} times: {anchor!r}")
        source = source.replace(anchor, text)
    plain = "the plugin trapped"
    said = plain + " — the guest printed: "
    rows = [
        {"printed": "", "times": 1, "ends": plain, "characters": len(plain)},
        {"printed": "  \n", "times": 1, "ends": plain, "characters": len(plain)},
        {"printed": "memory allocation of 9 bytes failed\n", "times": 1, "ends": "allocation of 9 bytes failed", "characters": len(said) + 35},
        {"printed": "é", "times": 2000, "ends": "éé", "characters": len(said) + 1024},
    ]
    fixture = path.parent / "🧪️tests/🧫️fixtures/🩺️guest-print.json"
    if not options.check:
        path.write_text(source, encoding="utf-8")
        fixture.parent.mkdir(parents=True, exist_ok=True)
        fixture.write_text(__import__("json").dumps(rows, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"{'would change' if options.check else 'changed'}: {CALL}")


if __name__ == "__main__":
    main()
