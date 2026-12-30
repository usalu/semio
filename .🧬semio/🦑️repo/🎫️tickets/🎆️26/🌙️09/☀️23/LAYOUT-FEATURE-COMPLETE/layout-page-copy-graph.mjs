/** 🔗️ Compares production page-copy graph remapping with Lodash. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import groupBy from "lodash/groupBy.js";
import sortBy from "lodash/sortBy.js";

const input = JSON.parse(readFileSync(new URL("./layout-page-copy-graph.json", import.meta.url), "utf8"));
const source = readFileSync("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🗃️arrange-page/🦀️.rs", "utf8");
const first = source.indexOf("fn first_by_id");
const last = source.indexOf("/// 🚧️ The reason a page");
assert.ok(first >= 0 && last > first);
const implementation = source.slice(first, last);
const out = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
mkdirSync(out, { recursive: true });
const staging = mkdtempSync(join(out, "page-copy-"));
try {
  const cases = input.map(row => {
    const frames = row.frames ?? Array.from({ length: row.count }, (_, i) => ["f" + i, "story" + i, i + 1 === row.count ? "" : "f" + (i + 1)]);
    const groups = row.groups ?? [frames.map(frame => frame[0])];
    const stories = row.stories ?? frames.map(frame => [frame[1], "text for " + frame[1]]);
    const encode = rows => "[" + rows.map(row => "[" + row.map(value => JSON.stringify(value)).join(",") + "]").join(",") + "]";
    return { frames, groups, stories, call: "run(&" + encode(frames) + ", &[" + groups.map(group => "&[" + group.map(value => JSON.stringify(value)).join(",") + "]").join(",") + "], &" + encode(stories) + ");" };
  });
  const file = join(staging, "page-copy.rs");
  const bin = join(staging, process.platform === "win32" ? "page-copy.exe" : "page-copy");
  writeFileSync(file, `
use std::collections::{BTreeMap, HashMap};
type Fault = &'static str;
const STORY_UNKNOWN: StoryUnknown = StoryUnknown;
struct StoryUnknown;
impl StoryUnknown { fn fault(&self) -> Fault { "story missing" } }
#[derive(Clone)]
enum Frame { Text { id: String, story_id: String, thread_next: Option<String> }, Shape { id: String } }
impl Frame { fn id(&self) -> &str { match self { Self::Text { id, .. } | Self::Shape { id } => id } } }
#[derive(Clone)]
struct Story { id: String, content: String }
#[derive(Clone)]
struct Group { frame_ids: Vec<String> }
#[derive(Clone)]
struct Page { id: String, name: String, background_drawing: Option<String>, frames: Vec<Frame>, groups: Vec<Group> }
struct LayoutSnapshot { stories: Vec<Story> }
#[derive(Default)]
struct Arranged { mutations: Vec<LayoutMutation> }
struct CreateStory { story: Story, index: Option<usize> }
enum LayoutMutation { CreateStory(CreateStory) }
fn derive_page_layers(_: &mut Page) {}
mod duplicate_selection {
    use super::*;
    pub fn copy_of(frame: &Frame, id: &str, _: (f64, f64), thread_next: Option<String>) -> Frame {
        match frame {
            Frame::Text { story_id, .. } => Frame::Text { id: id.into(), story_id: story_id.clone(), thread_next },
            Frame::Shape { .. } => Frame::Shape { id: id.into() },
        }
    }
}
${implementation}
fn run(frames: &[[&str; 3]], groups: &[&[&str]], stories: &[[&str; 2]]) {
    let source = Page {
        id:"p".into(), name:"source".into(), background_drawing:Some("drawing".into()),
        frames:frames.iter().map(|[id, story, next]| {
            if story.is_empty() { Frame::Shape { id:(*id).into() } }
            else { Frame::Text { id:(*id).into(), story_id:(*story).into(), thread_next:(!next.is_empty()).then(||(*next).into()) } }
        }).collect(),
        groups:groups.iter().map(|group| Group { frame_ids:group.iter().map(|id|(*id).into()).collect() }).collect(),
    };
    let document = LayoutSnapshot { stories:stories.iter().map(|[id, content]| Story { id:(*id).into(), content:(*content).into() }).collect() };
    let mut arranged = Arranged::default();
    let page = page_copy(&document, &source, &mut arranged, &|kind,id| Ok(format!("{kind}:{id}"))).unwrap();
    println!("<case>");
    for frame in &page.frames {
        match frame {
            Frame::Text { id, story_id, thread_next } => println!("F|{id}|{story_id}|{}", thread_next.as_deref().unwrap_or("")),
            Frame::Shape { id } => println!("H|{id}"),
        }
    }
    for group in &page.groups { println!("G|{}", group.frame_ids.join("|")); }
    for mutation in &arranged.mutations {
        let LayoutMutation::CreateStory(CreateStory { story, index }) = mutation;
        assert!(index.is_none());
        println!("S|{}|{}", story.id, story.content);
    }
}
fn main() { ${cases.map(row => row.call).join("\n")} }
`);
  execFileSync("rustc", ["--edition=2021", file, "-o", bin], { stdio: "inherit" });
  const measured = execFileSync(bin, { encoding: "utf8", maxBuffer: 8 * 1024 * 1024 }).trimEnd().split("<case>\n").slice(1);
  assert.equal(measured.length, cases.length);
  for (const [at, { frames, groups, stories }] of cases.entries()) {
    const allFrames = groupBy(frames, ([id]) => id);
    const allStories = groupBy(stories, ([id]) => id);
    const project = id => Object.hasOwn(allFrames, id) ? "frame:" + id : "";
    const expected = frames.map(([id, story, next]) => story ? ["F", "frame:" + id, "story:" + story, project(next)].join("|") : "H|frame:" + id);
    for (const group of groups) expected.push("G|" + sortBy(group.map(project).filter(Boolean)).join("|"));
    for (const story of new Set(frames.map(([, story]) => story).filter(Boolean))) expected.push("S|story:" + story + "|" + allStories[story][0][1]);
    assert.deepEqual(measured[at].trimEnd().split("\n"), expected);
  }
  console.log(cases.map(({ frames, stories }) => ({ frames: frames.length, stories: stories.length })));
} finally {
  rmSync(staging, { recursive: true, force: true });
}
