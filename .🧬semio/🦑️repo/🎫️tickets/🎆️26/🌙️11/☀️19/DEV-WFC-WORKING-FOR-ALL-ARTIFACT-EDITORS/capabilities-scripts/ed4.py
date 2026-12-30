exec(open(__file__.replace('ed4.py','ed.py')).read().split('# ============ wfc2d')[0])
base('🧊️3d')
rep('📌️panels/🔍️inspection/🦀️.rs','        run("solve", facts.text("Solve", "Lösen"), "solve"),\n    ];\n','        run("solve", facts.text("Solve", "Lösen"), "solve"),\n        run("reroll", facts.text("Re-roll seed", "Startwert neu würfeln"), "reroll-seed"),\n    ];\n')
# action bridge law
rep('🧪️tests/🔬️unit/🦀️.rs','        "change-seed" => r#"{"seed":3}"#,\n','        "change-seed" => r#"{"seed":3}"#,\n        "duplicate-tile" => r#"{"id":"x"}"#,\n        "reroll-seed" => "{}",\n')
