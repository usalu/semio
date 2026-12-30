/** 🎚️ Stages the photo detail controls in the isolated Pages release source. */
import { homedir } from "node:os";
import { join } from "node:path";

const source = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/📷️capture/🪟️windows/🖼️frames/🦀️.rs";
const target = Bun.file(join(homedir(), ".rb/rc-bdc1", source));
const old = await target.text();
const live = await Bun.file(source).text();
const start = "    let mut toolbar = semio_ui_contract::row().wrap(true).try_id(\"remodeling-frames.toolbar\")";
const end = "        body = body.try_child(child).map_err(|_| failed())?;";
const before = "    for child in [all, play_button(playing, labels)?, surface].into_iter().chain(controls) {\n";
const at = live.indexOf(start);
const next = live.indexOf(end, at);
if (at < 0 || next < 0 || old.split(before).length !== 2 || !live.slice(at, next).includes('"togglePhoto"')) {
  throw Error("Frames release anchors changed");
}
await Bun.write(target, old.replace(before, live.slice(at, next)));
