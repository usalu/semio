//! 🧐️ Unit tests of the validation: issue paths and codes, answer validity and completeness, schema violations.
//!
//! @see ../../🦀️.rs — the implementation under test

use super::*;
use semio_framework_course_tests_support::sheet::{quantity, quiz, text};
use course_schema::{BadgeRule, Challenge, Topic, ClassificationAnswer, Introduction, LeaderboardPeriod, MatchingAnswer, SheetClassificationTask, SheetDimension, SheetMatchingTask, SheetSortingTask, SortingAnswer, TaskKind, CHALLENGES};
use unicode_normalization::{is_nfc, UnicodeNormalization};

fn issue(path: &str, code: IssueCode) -> ValidationIssue {
    ValidationIssue { path: path.to_string(), code }
}

/// 🪞️ The fixture mockup decoded into the projected type and encoded again, so numeric spellings (`8` vs `8.0`) compare equal.
fn projected(value: &serde_json::Value) -> serde_json::Value {
    serde_json::to_value(serde_json::from_value::<course_schema::Mockup>(value.clone()).unwrap()).unwrap()
}

#[test]
fn software_mockup_vectors_agree_with_every_item_projection() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../../../../🧫️fixtures/🖥️mockups/🔣️.json")).unwrap();
    for vector in vectors.as_array().unwrap() {
        let mut document = serde_json::to_value(quiz()).unwrap();
        for task in document["tasks"].as_array_mut().unwrap() {
            task.as_object_mut().unwrap().remove("draw");
            task["items"][0]["mockup"] = vector["mockup"].clone();
        }
        let decoded = serde_json::from_value::<Quiz>(document);
        let accepted = decoded.as_ref().is_ok_and(|quiz| quiz_issues(quiz).is_empty());
        assert_eq!(accepted, vector["valid"].as_bool().unwrap(), "{}", vector["id"]);
        if !accepted { continue; }
        let quiz = decoded.unwrap();
        for challenge in CHALLENGES {
            let sheet = crate::sheet::sheet_of(&quiz, 42, challenge);
            let mut count = 0;
            for item in sheet.tasks.iter().flat_map(|task| task.items()) {
                if let Some(mockup) = &item.mockup {
                    count += 1;
                    assert_eq!(serde_json::to_value(mockup).unwrap(), projected(&vector["mockup"]));
                    let json = serde_json::to_value(item).unwrap();
                    for key in ["category", "value", "values", "explanation", "familiar"] { assert!(json.get(key).is_none(), "{key}"); }
                }
            }
            assert_eq!(count, 3);
        }
    }
}

fn badge(id: &str, rule: BadgeRule) -> Badge {
    Badge { id: id.to_string(), emoji: "🏅".to_string(), label: text(id), description: text(id), rule }
}

fn course() -> Course {
    Course {
        assignments: None,
        clips: None,
        unlocks: None,
        json_schema: None,
        schema: COURSE_SCHEMA.to_string(),
        id: "architecture".to_string(),
        title: text("Architecture"),
        short: None,
        introduction: Introduction { title: text("Welcome"), paragraphs: vec![text("Hello")] },
        quizzes: vec!["energy/🔣️.json".to_string()],
        topics: None,
        badges: vec![badge("perfect-energy", BadgeRule::PerfectQuiz { quiz: "energy".to_string(), challenge: None }), badge("sorter", BadgeRule::PerfectTasks { task_kind: Some(TaskKind::Sorting), quiz: None, challenge: Some(Challenge::Medium) }), badge("done", BadgeRule::CompletedQuizzes {})],
    }
}

#[test]
fn slugs_follow_the_schema_pattern() {
    for valid in ["a", "a-b", "0-9", "abc-123-x", &"a".repeat(64)] {
        assert!(is_slug(valid), "{valid}");
    }
    for invalid in ["", "-a", "a-", "a--b", "A", "a_b", "ä", "a b", &"a".repeat(65)] {
        assert!(!is_slug(invalid), "{invalid}");
    }
    assert_eq!(pointer("/profile", "a/~b"), "/profile/a~1~0b");
}

#[test]
fn the_reference_quiz_and_course_are_clean() {
    assert_eq!(quiz_issues(&quiz()), []);
    assert_eq!(course_issues(&course(), &[quiz()]), []);
}

#[test]
fn pooled_timing_boundaries_have_shared_issue_codes() {
    let source: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧺️balanced-pools/🔣️.json")).unwrap();
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧺️balanced-pools/🩺️validation.json")).unwrap();
    for vector in vectors {
        let mut document = source.clone();
        document["tasks"][0]["pool"]["seconds"] = vector["seconds"].clone();
        let quiz: Quiz = serde_json::from_value(document).unwrap();
        assert_eq!(serde_json::to_value(quiz_issues(&quiz)).unwrap(), vector["issues"], "{}", vector["id"]);
    }
}

#[test]
fn architecture_topic_vectors_agree_with_the_read_model() {
    let site = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|root| root.join("🎓️teaching/🏛️architecture/📚️course")).find(|site| site.is_dir()).unwrap();
    let read = |path: &std::path::Path| serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(path).unwrap()).unwrap();
    let fixture = read(&site.join("🧫️fixtures/🗂️topics/🔣️.json"));
    let document = read(&site.join("🔣️.json"));
    let course: Course = serde_json::from_value(document.clone()).unwrap();
    let quizzes: Vec<Quiz> = course.quizzes.iter().map(|path| serde_json::from_value(read(&site.join(path))).unwrap()).collect();
    assert_eq!(course_issues(&course, &quizzes), []);
    assert_eq!(serde_json::to_value(&course.topics).unwrap(), fixture["topics"]);
    let view = crate::views::course_view(&course, &quizzes);
    assert_eq!(serde_json::to_value(&view.topics).unwrap(), fixture["topics"]);
    assert_eq!(course_view_issues(&view), []);
    for reserved in fixture["reserved"].as_array().unwrap() {
        let mut invalid = course.clone();
        invalid.topics.as_mut().unwrap()[1].id = reserved.as_str().unwrap().to_string();
        assert!(course_issues(&invalid, &quizzes).contains(&issue("/topics/1/id", IssueCode::ValueInvalid)));
        assert!(course_view_issues(&crate::views::course_view(&invalid, &quizzes)).contains(&issue("/topics/1/id", IssueCode::ValueInvalid)));
        let mut loaded = quizzes.clone();
        loaded[0].id = reserved.as_str().unwrap().to_string();
        assert!(course_issues(&course, &loaded).contains(&issue("/quizzes/0", IssueCode::ValueInvalid)));
        assert!(course_view_issues(&crate::views::course_view(&course, &loaded)).contains(&issue("/quizzes/0/id", IssueCode::ValueInvalid)));
    }
    for vector in fixture["rejected"].as_array().unwrap() {
        let mut invalid = document.clone();
        let index = vector["topic"].as_u64().unwrap() as usize;
        invalid["topics"][index][vector["property"].as_str().unwrap()] = vector["value"].clone();
        let invalid: Course = serde_json::from_value(invalid).unwrap();
        let issues = serde_json::to_value(course_issues(&invalid, &quizzes)).unwrap();
        assert!(issues.as_array().unwrap().iter().any(|issue| issue["path"] == vector["path"] && issue["code"] == vector["code"]), "{}", vector["id"]);
        let view_issues = serde_json::to_value(course_view_issues(&crate::views::course_view(&invalid, &quizzes))).unwrap();
        assert!(view_issues.as_array().unwrap().iter().any(|issue| issue["path"] == vector["path"] && issue["code"] == vector["code"]), "{}", vector["id"]);
    }
    for vector in fixture["viewRejected"].as_array().unwrap() {
        let mut invalid = serde_json::to_value(&view).unwrap();
        let parts = vector["path"].as_array().unwrap();
        let mut holder = &mut invalid;
        for part in &parts[..parts.len() - 1] {
            holder = if holder.is_array() { &mut holder[part.as_str().unwrap().parse::<usize>().unwrap()] } else { &mut holder[part.as_str().unwrap()] };
        }
        holder[parts.last().unwrap().as_str().unwrap()] = vector["value"].clone();
        assert!(serde_json::from_value::<CourseView>(invalid).map(|view| !course_view_issues(&view).is_empty()).unwrap_or(true), "{}", vector["id"]);
    }
    let mut duplicate = view.clone();
    duplicate.quizzes.push(duplicate.quizzes[0].clone());
    assert!(course_view_issues(&duplicate).contains(&issue(&format!("/quizzes/{}/id", view.quizzes.len()), IssueCode::DuplicateId)));
}

#[test]
fn quiz_structure_issues_are_reported_by_pointer() {
    let mut quiz = quiz();
    quiz.schema = "semio.quiz/v2".to_string();
    quiz.id = "Energy".to_string();
    quiz.emoji = String::new();
    quiz.title.de = String::new();
    let Task::Classification(classification) = &mut quiz.tasks[0] else { unreachable!() };
    classification.draw = Some(9);
    if let Some(axes) = classification.axes.as_mut() {
        axes.truncate(2);
    }
    let Task::Sorting(sorting) = &mut quiz.tasks[1] else { unreachable!() };
    sorting.draw = Some(1);
    sorting.quantity.unit = "x".repeat(33);
    sorting.items[1].id = "s0".to_string();
    let Task::Matching(matching) = &mut quiz.tasks[2] else { unreachable!() };
    matching.items.truncate(1);
    matching.dimensions[0].quantity = quantity("", Scale::Linear);
    assert_eq!(
        quiz_issues(&quiz),
        [
            issue("/emoji", IssueCode::LengthInvalid),
            issue("/id", IssueCode::SlugInvalid),
            issue("/schema", IssueCode::ValueInvalid),
            issue("/tasks/0/axes", IssueCode::ItemsTooFew),
            issue("/tasks/0/categories/0/profile/cost", IssueCode::AxisUnknown),
            issue("/tasks/0/categories/1/profile/cost", IssueCode::AxisUnknown),
            issue("/tasks/0/categories/2/profile/cost", IssueCode::AxisUnknown),
            issue("/tasks/0/draw", IssueCode::DrawExceedsItems),
            issue("/tasks/1/draw", IssueCode::BelowMinimum),
            issue("/tasks/1/items/1/id", IssueCode::DuplicateId),
            issue("/tasks/1/quantity/unit", IssueCode::LengthInvalid),
            issue("/tasks/2/dimensions/0/quantity/label/en", IssueCode::LengthInvalid),
            issue("/tasks/2/dimensions/0/quantity/unit", IssueCode::LengthInvalid),
            issue("/tasks/2/items", IssueCode::ItemsTooFew),
            issue("/title/de", IssueCode::LengthInvalid),
        ]
    );
}

#[test]
fn quiz_semantic_issues_are_reported_by_pointer() {
    let mut quiz = quiz();
    quiz.tasks.push(quiz.tasks[1].clone());
    let Task::Classification(classification) = &mut quiz.tasks[0] else { unreachable!() };
    classification.items[3].category = "future".to_string();
    classification.items[2].category = "Old".to_string();
    let axes = classification.axes.as_deref_mut().unwrap_or_default();
    axes[1].max = axes[1].min;
    let profile = classification.categories[0].profile.get_or_insert_with(BTreeMap::new);
    profile.remove("heat");
    profile.insert("light/~x".to_string(), 1.0);
    profile.insert("cost".to_string(), 11.0);
    classification.categories[1].profile = Some(BTreeMap::new());
    let Task::Sorting(sorting) = &mut quiz.tasks[1] else { unreachable!() };
    sorting.items[0].value = 0.0;
    let Task::Matching(matching) = &mut quiz.tasks[2] else { unreachable!() };
    matching.items[0].values.remove("load");
    matching.items[1].values.insert("demand".to_string(), -1.0);
    matching.items[2].values.insert("area".to_string(), 3.0);
    assert_eq!(
        quiz_issues(&quiz),
        [
            issue("/tasks/0/axes/1/max", IssueCode::AxisRangeInvalid),
            issue("/tasks/0/categories/0/profile/cost", IssueCode::ProfileOutOfRange),
            issue("/tasks/0/categories/0/profile/heat", IssueCode::ProfileIncomplete),
            issue("/tasks/0/categories/0/profile/light~1~0x", IssueCode::AxisUnknown),
            issue("/tasks/0/categories/0/profile/light~1~0x", IssueCode::SlugInvalid),
            issue("/tasks/0/categories/1/profile", IssueCode::PropertiesTooFew),
            issue("/tasks/0/categories/1/profile/cool", IssueCode::ProfileIncomplete),
            issue("/tasks/0/categories/1/profile/cost", IssueCode::ProfileIncomplete),
            issue("/tasks/0/categories/1/profile/heat", IssueCode::ProfileIncomplete),
            issue("/tasks/0/items/2/category", IssueCode::SlugInvalid),
            issue("/tasks/0/items/3/category", IssueCode::CategoryUnknown),
            issue("/tasks/1/items/0/value", IssueCode::ValueNotPositive),
            issue("/tasks/2/items/0/values/load", IssueCode::ValueMissing),
            issue("/tasks/2/items/1/values/demand", IssueCode::ValueNotPositive),
            issue("/tasks/2/items/2/values/area", IssueCode::DimensionUnknown),
            issue("/tasks/3/id", IssueCode::DuplicateId),
        ]
    );
}

#[test]
fn profiles_without_axes_report_missing_axes_only() {
    let mut quiz = quiz();
    let Task::Classification(classification) = &mut quiz.tasks[0] else { unreachable!() };
    classification.axes = None;
    assert_eq!(quiz_issues(&quiz), (0..3).map(|index| issue(&format!("/tasks/0/categories/{index}/profile"), IssueCode::AxesMissing)).collect::<Vec<_>>());
}

#[test]
fn short_labels_hold_one_to_forty_code_points_in_each_language() {
    assert_eq!(SHORT_LENGTH, 40);
    let short = |en: &str, de: &str| Some(Text { en: en.to_string(), de: de.to_string() });
    let mut quiz = quiz();
    let Task::Classification(classification) = &mut quiz.tasks[0] else { unreachable!() };
    classification.items[0].short = short(&"ä".repeat(40), "Kurz");
    classification.categories[1].short = short("", "Niedrig");
    if let Some(axes) = classification.axes.as_mut() {
        axes[2].short = short("cost", &"x".repeat(41));
    }
    let Task::Sorting(sorting) = &mut quiz.tasks[1] else { unreachable!() };
    sorting.quantity.short = short("power", "");
    sorting.items[2].short = short(&"🔥".repeat(41), "Feuer");
    (sorting.items[3].familiar, sorting.items[4].familiar) = (Some(true), Some(false));
    let Task::Matching(matching) = &mut quiz.tasks[2] else { unreachable!() };
    matching.dimensions[1].quantity.short = short(&"y".repeat(41), "Bedarf");
    matching.items[0].short = short("m", &"z".repeat(40));
    matching.items[1].short = short("", "");
    assert_eq!(
        quiz_issues(&quiz),
        [
            issue("/tasks/0/axes/2/short/de", IssueCode::LengthInvalid),
            issue("/tasks/0/categories/1/short/en", IssueCode::LengthInvalid),
            issue("/tasks/1/items/2/short/en", IssueCode::LengthInvalid),
            issue("/tasks/1/quantity/short/de", IssueCode::LengthInvalid),
            issue("/tasks/2/dimensions/1/quantity/short/en", IssueCode::LengthInvalid),
            issue("/tasks/2/items/1/short/de", IssueCode::LengthInvalid),
            issue("/tasks/2/items/1/short/en", IssueCode::LengthInvalid),
        ]
    );
}

#[test]
fn quiz_and_course_short_labels_hold_at_most_forty_code_points() {
    let mut valid = quiz();
    valid.short = Some(Text { en: "Physics".to_string(), de: "Physik".to_string() });
    assert_eq!(quiz_issues(&valid), []);
    let mut invalid = quiz();
    invalid.short = Some(Text { en: "p".repeat(41), de: "Physik".to_string() });
    assert_eq!(quiz_issues(&invalid), [issue("/short/en", IssueCode::LengthInvalid)]);
    let mut document = course();
    document.short = Some(Text { en: "A&T".to_string(), de: "A&T".to_string() });
    assert_eq!(course_issues(&document, &[quiz()]), []);
    document.short = Some(Text { en: "A&T".to_string(), de: "q".repeat(41) });
    assert_eq!(course_issues(&document, &[quiz()]), [issue("/short/de", IssueCode::LengthInvalid)]);
}

#[test]
fn quiz_emoji_is_required_and_holds_one_to_sixteen_code_points() {
    let with = |emoji: &str| quiz_issues(&Quiz { emoji: emoji.to_string(), ..quiz() });
    for valid in ["⚡", "❄️", "👨‍👩‍👧‍👦", &"x".repeat(16)] {
        assert_eq!(with(valid), [], "{valid}");
    }
    for invalid in ["", &"🔥".repeat(17)] {
        assert_eq!(with(invalid), [issue("/emoji", IssueCode::LengthInvalid)], "{invalid}");
    }
    let mut document = serde_json::to_value(quiz()).unwrap_or_default();
    if let Some(object) = document.as_object_mut() {
        object.remove("emoji");
    }
    assert!(serde_json::from_value::<Quiz>(document).is_err());
}

#[test]
fn course_issues_cover_paths_quizzes_and_badges() {
    let mut course = course();
    course.schema = "semio.quiz/v1".to_string();
    course.introduction.paragraphs.clear();
    course.quizzes.push("energy/🔣️.json".to_string());
    course.quizzes.push(String::new());
    course.badges.push(badge("sorter", BadgeRule::PerfectQuiz { quiz: "heating".to_string(), challenge: Some(Challenge::Hard) }));
    course.badges.push(badge("matcher", BadgeRule::PerfectTasks { task_kind: Some(TaskKind::Matching), quiz: Some("cooling".to_string()), challenge: None }));
    course.badges.push(badge("none", BadgeRule::PerfectTasks { task_kind: Some(TaskKind::Classification), quiz: Some("other".to_string()), challenge: Some(Challenge::Expert) }));
    course.badges.push(badge("bad", BadgeRule::PerfectQuiz { quiz: "Heating".to_string(), challenge: None }));
    course.badges[0].emoji = String::new();
    let mut other = quiz();
    other.id = "other".to_string();
    other.tasks.remove(0);
    assert_eq!(
        course_issues(&course, &[quiz(), other, quiz(), quiz()]),
        [
            issue("/badges/0/emoji", IssueCode::LengthInvalid),
            issue("/badges/3/id", IssueCode::DuplicateId),
            issue("/badges/3/rule/quiz", IssueCode::QuizUnknown),
            issue("/badges/4/rule/quiz", IssueCode::QuizUnknown),
            issue("/badges/5/rule", IssueCode::BadgeUnreachable),
            issue("/badges/6/rule/quiz", IssueCode::SlugInvalid),
            issue("/introduction/paragraphs", IssueCode::ItemsTooFew),
            issue("/quizzes", IssueCode::QuizCountMismatch),
            issue("/quizzes/1", IssueCode::DuplicatePath),
            issue("/quizzes/2", IssueCode::DuplicateId),
            issue("/quizzes/2", IssueCode::LengthInvalid),
            issue("/quizzes/3", IssueCode::DuplicateId),
            issue("/schema", IssueCode::ValueInvalid),
        ]
    );
}

#[test]
fn issues_serialize_as_path_and_kebab_code() {
    let json = serde_json::to_string(&issue("/tasks/0/id", IssueCode::ValueNotPositive)).unwrap_or_default();
    assert_eq!(json, r#"{"path":"/tasks/0/id","code":"value-not-positive"}"#);
    for code in [IssueCode::TypeInvalid, IssueCode::ProfileOutOfRange, IssueCode::BadgeUnreachable, IssueCode::ItemsTooFew] {
        assert_eq!(serde_json::to_value(code).ok(), Some(serde_json::Value::String(code.as_str().to_string())));
    }
}

fn items(ids: &[&str]) -> Vec<SheetItem> {
    ids.iter().map(|id| SheetItem { mockup: None, id: (*id).to_string(), label: text(id), short: None, icon: None }).collect()
}

fn classification_sheet() -> SheetTask {
    let Task::Classification(task) = &quiz().tasks[0] else { unreachable!() };
    SheetTask::Classification(SheetClassificationTask { id: "c".to_string(), title: text("c"), prompt: text("c"), icon: None, axes: None, categories: task.categories.clone(), items: items(&["a", "b"]), seconds: None })
}

fn sorting_sheet(scale: Scale, keys: Option<&[f64]>) -> SheetTask {
    SheetTask::Sorting(SheetSortingTask { id: "s".to_string(), title: text("s"), prompt: text("s"), icon: None, quantity: quantity("W", scale), keys: keys.map(<[f64]>::to_vec), items: items(&["a", "b", "c"]), seconds: None })
}

fn matching_sheet_of(load: Option<&[f64]>, demand: Option<&[f64]>) -> SheetTask {
    let dimension = |id: &str, scale: Scale, cards: Option<&[f64]>| SheetDimension { id: id.to_string(), quantity: quantity("W", scale), icon: None, cards: cards.map(<[f64]>::to_vec) };
    SheetTask::Matching(SheetMatchingTask { id: "m".to_string(), title: text("m"), prompt: text("m"), icon: None, dimensions: vec![dimension("load", Scale::Linear, load), dimension("demand", Scale::Logarithmic, demand)], items: items(&["x", "y"]), seconds: None })
}

fn matching_sheet() -> SheetTask {
    SheetTask::Matching(SheetMatchingTask { id: "m".to_string(), title: text("m"), prompt: text("m"), icon: None, dimensions: vec![SheetDimension { id: "load".to_string(), quantity: quantity("W", Scale::Linear), icon: None, cards: Some(vec![1.0, 2.0]) }], items: items(&["x", "y"]), seconds: None })
}

fn classify(pairs: &[(&str, &str)]) -> Answer {
    Answer::Classification(ClassificationAnswer { assignments: pairs.iter().map(|(item, category)| ((*item).to_string(), (*category).to_string())).collect() })
}

fn order(ids: &[&str]) -> Answer {
    Answer::Sorting(SortingAnswer { order: ids.iter().map(|id| (*id).to_string()).collect(), guesses: None })
}

fn assign(dimensions: &[(&str, &[(&str, usize)])]) -> Answer {
    Answer::Matching(MatchingAnswer { assignments: Some(dimensions.iter().map(|(dimension, cards)| ((*dimension).to_string(), cards.iter().map(|(item, card)| ((*item).to_string(), *card)).collect())).collect()), guesses: None })
}

fn guess(dimensions: &[(&str, &[(&str, f64)])]) -> Answer {
    Answer::Matching(MatchingAnswer { assignments: None, guesses: Some(dimensions.iter().map(|(dimension, guesses)| ((*dimension).to_string(), guesses.iter().map(|(item, guess)| ((*item).to_string(), *guess)).collect())).collect()) })
}

#[test]
fn classification_answers_must_reference_the_sheet() {
    let sheet = classification_sheet();
    assert_eq!(answer_rejection(&sheet, &classify(&[("a", "low")])), None);
    assert_eq!(answer_rejection(&sheet, &classify(&[])), None);
    assert_eq!(answer_rejection(&sheet, &classify(&[("c", "low")])), Some(Rejection::AnswerInvalid));
    assert_eq!(answer_rejection(&sheet, &classify(&[("a", "future")])), Some(Rejection::AnswerInvalid));
    assert_eq!(answer_rejection(&sheet, &order(&["a", "b"])), Some(Rejection::AnswerInvalid));
    assert!(!answer_complete(&sheet, Some(&classify(&[("a", "low")]))));
    assert!(answer_complete(&sheet, Some(&classify(&[("a", "low"), ("b", "old")]))));
    assert!(!answer_complete(&sheet, None));
}

#[test]
fn sorting_answers_must_be_a_bijection_onto_the_sheet_items() {
    for sheet in [sorting_sheet(Scale::Linear, Some(&[1.0, 2.0, 3.0])), sorting_sheet(Scale::Linear, None)] {
        assert_eq!(answer_rejection(&sheet, &order(&["c", "a", "b"])), None);
        for invalid in [&["a", "b"][..], &["a", "b", "b"], &["a", "b", "c", "a"], &["a", "b", "d"]] {
            assert_eq!(answer_rejection(&sheet, &order(invalid)), Some(Rejection::AnswerInvalid), "{invalid:?}");
        }
        assert_eq!(answer_rejection(&sheet, &classify(&[])), Some(Rejection::AnswerInvalid));
        assert!(!answer_complete(&sheet, Some(&classify(&[]))));
        assert!(!answer_complete(&sheet, None));
    }
}

fn guessed(ids: &[&str], guesses: &[(&str, f64)]) -> Answer {
    Answer::Sorting(SortingAnswer { order: ids.iter().map(|id| (*id).to_string()).collect(), guesses: Some(guesses.iter().map(|(item, guess)| ((*item).to_string(), *guess)).collect()) })
}

#[test]
fn a_sorting_that_shows_the_keys_is_complete_with_its_order_and_takes_no_guesses() {
    for scale in [Scale::Linear, Scale::Logarithmic] {
        let sheet = sorting_sheet(scale, Some(&[1.0, 2.0, 3.0]));
        assert_eq!(answer_rejection(&sheet, &order(&["c", "a", "b"])), None);
        assert!(answer_complete(&sheet, Some(&order(&["c", "a", "b"]))));
        for refused in [guessed(&["a", "b", "c"], &[("a", 1.0), ("b", 2.0), ("c", 3.0)]), guessed(&["a", "b", "c"], &[("b", 2.0)]), guessed(&["a", "b", "c"], &[])] {
            assert_eq!(answer_rejection(&sheet, &refused), Some(Rejection::AnswerInvalid), "{refused:?}");
        }
    }
}

#[test]
fn a_sorting_that_hides_the_keys_is_complete_once_every_item_has_a_guess() {
    let sheet = sorting_sheet(Scale::Logarithmic, None);
    for (answer, complete) in [
        (guessed(&["a", "b", "c"], &[("a", 1.0), ("b", 2.0), ("c", 3.0)]), true),
        (guessed(&["c", "b", "a"], &[("a", 9.0), ("b", 9.0), ("c", 0.001)]), true),
        (guessed(&["a", "b", "c"], &[("a", 1.0), ("c", 3.0)]), false),
        (guessed(&["a", "b", "c"], &[]), false),
        (order(&["a", "b", "c"]), false),
    ] {
        assert_eq!(answer_rejection(&sheet, &answer), None, "{answer:?}");
        assert_eq!(answer_complete(&sheet, Some(&answer)), complete, "{answer:?}");
    }
}

#[test]
fn sorting_guesses_must_name_items_be_finite_and_ascend_along_the_order() {
    let (linear, logarithmic) = (sorting_sheet(Scale::Linear, None), sorting_sheet(Scale::Logarithmic, None));
    let rejected = |sheet: &SheetTask, answer: Answer| assert_eq!(answer_rejection(sheet, &answer), Some(Rejection::AnswerInvalid));
    for valid in [guessed(&["a", "b", "c"], &[("a", 1.0), ("b", 2.0), ("c", 3.0)]), guessed(&["a", "b", "c"], &[("a", 1.0), ("b", 1.0), ("c", 1.0)]), guessed(&["c", "a", "b"], &[("c", 0.5), ("b", 9.0)]), guessed(&["c", "a", "b"], &[("a", 7.0)]), guessed(&["a", "b", "c"], &[])] {
        assert_eq!(answer_rejection(&linear, &valid), None, "{valid:?}");
        assert_eq!(answer_rejection(&logarithmic, &valid), None, "{valid:?}");
    }
    assert_eq!(answer_rejection(&linear, &guessed(&["a", "b", "c"], &[("a", -3.0), ("b", 0.0), ("c", 1.0)])), None, "a linear quantity may be guessed at or below zero");
    rejected(&logarithmic, guessed(&["a", "b", "c"], &[("a", 0.0)]));
    rejected(&logarithmic, guessed(&["a", "b", "c"], &[("c", -1.0)]));
    rejected(&linear, guessed(&["a", "b", "c"], &[("a", 1.0), ("d", 2.0)]));
    rejected(&linear, guessed(&["a", "b", "c"], &[("a", 3.0), ("b", 2.0)]));
    rejected(&linear, guessed(&["a", "b", "c"], &[("a", 3.0), ("c", 2.0)]));
    rejected(&linear, guessed(&["c", "a", "b"], &[("a", 1.0), ("c", 2.0)]));
    for guess in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        rejected(&linear, guessed(&["a", "b", "c"], &[("b", guess)]));
    }
    rejected(&linear, guessed(&["a", "b"], &[("a", 1.0), ("b", 2.0)]));
    assert!(serde_json::from_value::<Answer>(serde_json::json!({"kind": "sorting", "order": ["a"], "guesses": {"a": "1"}})).is_err());
    assert!(serde_json::from_value::<Answer>(serde_json::json!({"kind": "sorting", "order": ["a"], "guesses": [1]})).is_err());
}

#[test]
fn shared_answer_vectors_of_the_python_reference_hold() {
    use course_schema::testkit::{entries, fixture, typed};
    let vectors = fixture("answer-validation");
    let sheet_tasks: Vec<SheetTask> = entries(&vectors["sheetTasks"]).iter().map(typed).collect();
    let mut differing = Vec::new();
    for vector in entries(&vectors["vectors"]) {
        let sheet_task = sheet_tasks.iter().find(|task| Some(task.id().as_str()) == vector["sheetTask"].as_str()).unwrap_or_else(|| panic!("{}", vector["sheetTask"]));
        let answer: Option<Answer> = vector.get("answer").map(typed);
        let rejection = answer.as_ref().map(|answer| answer_rejection(sheet_task, answer).map(|rejection| rejection.as_str()));
        if rejection.is_some_and(|rejection| rejection != vector["expected"]["rejection"].as_str()) || vector["expected"]["complete"].as_bool().is_some_and(|complete| answer_complete(sheet_task, answer.as_ref()) != complete) {
            differing.push(vector["id"].to_string());
        }
    }
    assert_eq!(differing, Vec::<String>::new());
    for vector in entries(&vectors["malformed"]) {
        assert!(serde_json::from_value::<Answer>(vector["answer"].clone()).is_err(), "{} violates the schema, so serde refuses it", vector["id"]);
        assert_eq!(vector["expected"]["rejection"].as_str(), Some(Rejection::AnswerInvalid.as_str()), "{}", vector["id"]);
    }
}

#[test]
fn schema_violations_are_refused_by_serde_or_reported() {
    use course_schema::testkit::{entries, fixture, typed};
    for vector in entries(&fixture("schema-conformance")["rejected"]) {
        let document = vector["document"].clone();
        let issues = match vector["definition"].as_str() {
            Some("Quiz") => serde_json::from_value::<Quiz>(document).map(|quiz| quiz_issues(&quiz)),
            Some("Course") => serde_json::from_value::<Course>(document).map(|course| course_issues(&course, &[]).into_iter().filter(|issue| issue.code != IssueCode::QuizCountMismatch).collect()),
            other => panic!("{other:?}"),
        };
        assert!(issues.as_ref().map_or(true, |issues| !issues.is_empty()), "{} ({}) was accepted", vector["id"], vector["violates"]);
    }
    for case in ["sheet-assembly", "badge-rules", "learner-lifecycle", "leaderboard"] {
        let vectors = fixture(case);
        let quizzes: Vec<Quiz> = entries(&vectors["quizzes"]).iter().map(typed).collect();
        for quiz in &quizzes {
            assert_eq!(quiz_issues(quiz), [], "{case}/{}", quiz.id);
        }
        if let Some(course) = vectors.get("course") {
            assert_eq!(course_issues(&typed(course), &quizzes), [], "{case}/course");
        }
    }
}

#[test]
fn matching_answers_use_each_card_once_per_dimension() {
    let sheet = matching_sheet();
    assert_eq!(answer_rejection(&sheet, &assign(&[("load", &[("x", 1), ("y", 0)])])), None);
    assert_eq!(answer_rejection(&sheet, &assign(&[("load", &[("x", 1)])])), None);
    assert_eq!(answer_rejection(&sheet, &assign(&[("load", &[("x", 1), ("y", 1)])])), Some(Rejection::AnswerInvalid));
    assert_eq!(answer_rejection(&sheet, &assign(&[("load", &[("x", 2)])])), Some(Rejection::AnswerInvalid));
    assert_eq!(answer_rejection(&sheet, &assign(&[("load", &[("z", 0)])])), Some(Rejection::AnswerInvalid));
    assert_eq!(answer_rejection(&sheet, &assign(&[("area", &[("x", 0)])])), Some(Rejection::AnswerInvalid));
    assert!(answer_complete(&sheet, Some(&assign(&[("load", &[("x", 1), ("y", 0)])]))));
    assert!(!answer_complete(&sheet, Some(&assign(&[("load", &[("x", 1)])]))));
    assert!(!answer_complete(&sheet, Some(&assign(&[]))));
    assert_eq!(answer_rejection(&sheet, &assign(&[])), None);
}

#[test]
fn a_matching_that_shows_the_keys_takes_card_assignments_and_no_guesses() {
    let sheet = matching_sheet_of(Some(&[1.0, 2.0]), Some(&[10.0, 20.0]));
    let whole = assign(&[("load", &[("x", 1), ("y", 0)]), ("demand", &[("x", 0), ("y", 1)])]);
    assert_eq!(answer_rejection(&sheet, &whole), None);
    assert!(answer_complete(&sheet, Some(&whole)));
    assert!(!answer_complete(&sheet, Some(&assign(&[("load", &[("x", 1), ("y", 0)])]))));
    let Answer::Matching(assigned) = &whole else { unreachable!() };
    let both = Answer::Matching(MatchingAnswer { guesses: Some(BTreeMap::new()), ..assigned.clone() });
    let neither = Answer::Matching(MatchingAnswer { assignments: None, guesses: None });
    for refused in [guess(&[("load", &[("x", 1.0), ("y", 2.0)]), ("demand", &[("x", 10.0), ("y", 20.0)])]), guess(&[]), both] {
        assert_eq!(answer_rejection(&sheet, &refused), Some(Rejection::AnswerInvalid), "{refused:?}");
    }
    assert_eq!(answer_rejection(&sheet, &neither), Some(Rejection::AnswerInvalid), "where the keys show, the assignments are the answer, as before");
    assert!(!answer_complete(&sheet, Some(&neither)));
    assert!(!answer_complete(&sheet, Some(&guess(&[("load", &[("x", 1.0), ("y", 2.0)]), ("demand", &[("x", 10.0), ("y", 20.0)])]))));
}

#[test]
fn a_matching_that_hides_the_keys_takes_guesses_that_fit_their_dimension_and_no_assignments() {
    let sheet = matching_sheet_of(None, None);
    let whole = guess(&[("load", &[("x", -3.0), ("y", 0.0)]), ("demand", &[("x", 0.5), ("y", 0.5)])]);
    for (answer, complete) in [
        (whole.clone(), true),
        (guess(&[("load", &[("x", 1.0), ("y", 1.0)]), ("demand", &[("y", 20.0)])]), false),
        (guess(&[("load", &[("x", 1.0), ("y", 1.0)])]), false),
        (guess(&[("load", &[]), ("demand", &[])]), false),
        (guess(&[]), false),
        (Answer::Matching(MatchingAnswer { assignments: None, guesses: None }), false),
    ] {
        assert_eq!(answer_rejection(&sheet, &answer), None, "{answer:?}");
        assert_eq!(answer_complete(&sheet, Some(&answer)), complete, "{answer:?}");
    }
    let Answer::Matching(guessed) = &whole else { unreachable!() };
    let both = Answer::Matching(MatchingAnswer { assignments: Some(BTreeMap::new()), ..guessed.clone() });
    for refused in [
        assign(&[("load", &[("x", 0)])]),
        assign(&[]),
        both,
        guess(&[("demand", &[("x", 0.0)])]),
        guess(&[("demand", &[("y", -2.0)])]),
        guess(&[("load", &[("z", 1.0)])]),
        guess(&[("area", &[("x", 1.0)])]),
        guess(&[("load", &[("x", f64::NAN)])]),
        guess(&[("load", &[("x", f64::INFINITY)])]),
        guess(&[("demand", &[("x", f64::NEG_INFINITY)])]),
    ] {
        assert_eq!(answer_rejection(&sheet, &refused), Some(Rejection::AnswerInvalid), "{refused:?}");
    }
    assert_eq!(answer_rejection(&sheet, &order(&["x", "y"])), Some(Rejection::AnswerInvalid));
    assert!(!answer_complete(&sheet, None));
}

#[test]
fn a_matching_with_any_dimension_without_cards_hides_the_keys() {
    let sheet = matching_sheet_of(Some(&[1.0, 2.0]), None);
    assert_eq!(answer_rejection(&sheet, &assign(&[("load", &[("x", 1), ("y", 0)])])), Some(Rejection::AnswerInvalid));
    let guessed = guess(&[("load", &[("x", 1.0), ("y", 2.0)]), ("demand", &[("x", 10.0), ("y", 20.0)])]);
    assert_eq!(answer_rejection(&sheet, &guessed), None);
    assert!(!answer_complete(&sheet, Some(&guessed)), "the dimension with cards waits for card assignments no valid answer carries");
    assert!(serde_json::from_value::<Answer>(serde_json::json!({"kind": "matching", "guesses": {"load": {"x": "1"}}})).is_err());
    assert!(serde_json::from_value::<Answer>(serde_json::json!({"kind": "matching", "assignments": {"load": {"x": -1}}})).is_err());
    assert!(serde_json::from_value::<Answer>(serde_json::json!({"kind": "matching", "assignments": {"load": {"x": 0.5}}})).is_err());
    assert_eq!(serde_json::from_value::<Answer>(serde_json::json!({"kind": "matching"})).ok(), Some(Answer::Matching(MatchingAnswer { assignments: None, guesses: None })));
}

#[test]
fn handles_are_trimmed_collapsed_folded_and_keyed_in_lowercase() {
    let normalized = |display: &str, key: &str| Some(NormalizedHandle { display: display.to_string(), key: key.to_string() });
    assert_eq!(normalize_handle("  Ada \t Lovelace\u{3000}"), normalized("Ada Lovelace", "ada lovelace"));
    assert_eq!(normalize_handle("\u{2003}ÄRGER\u{a0}"), normalized("ÄRGER", "ärger"));
    assert_eq!(normalize_handle("GROẞ Straße"), normalized("GROẞ Straße", "groß straße"));
    assert_eq!(normalize_handle("O\u{2019}Brien"), normalized("O'Brien", "o'brien"));
    assert_eq!(normalize_handle("Anna-Lena_2 jr."), normalized("Anna-Lena_2 jr.", "anna-lena_2 jr."));
    assert_eq!(normalize_handle("\u{130}pek"), normalized("\u{130}pek", "i\u{307}pek"));
    assert_eq!(normalize_handle(&"x".repeat(HANDLE_MAX)).map(|handle| handle.key.len()), Some(64));
    assert_eq!(normalize_handle(&format!("{}a", " ".repeat(HANDLE_INPUT_MAX - 1))).map(|handle| handle.display), Some("a".to_string()));
    for refused in ["", " \n ", "'", "...", "' -", &"ü".repeat(HANDLE_MAX + 1), &format!("{}a", " ".repeat(HANDLE_INPUT_MAX))] {
        assert_eq!(normalize_handle(refused), None, "{refused:?}");
    }
}

#[test]
fn handles_refuse_invisible_bidirectional_control_and_combining_characters_and_other_scripts() {
    for point in [0x00u32, 0x07, 0x1B, 0x1F, 0x7F, 0x80, 0xAD, 0x180E, 0x200B, 0x200C, 0x200D, 0x200E, 0x200F, 0x202A, 0x202E, 0x2060, 0x2066, 0x2069, 0xFEFF, 0x0301, 0x0308, 0x0430, 0x03BF, 0xFF21, 0x1D400, 0x1F98A] {
        let character = char::from_u32(point).unwrap_or_else(|| unreachable!());
        assert_eq!(normalize_handle(&format!("Ada{character}Lovelace")), None, "U+{point:04X}");
    }
    let decomposed: String = "André".nfd().collect();
    assert_eq!(normalize_handle(&decomposed), None);
    assert_eq!(normalize_handle(&decomposed.nfc().collect::<String>()).map(|handle| handle.key), Some("andré".to_string()));
}

#[test]
fn the_handle_tables_are_the_ones_the_unicode_data_derives() {
    let blocks = [(0x0000u32, 0x024Fu32), (0x1E00, 0x1EFF)];
    for character in (0..=0x10FFFFu32).filter_map(char::from_u32) {
        let point = u32::from(character);
        assert_eq!(within(&WHITE_SPACE, point), character.is_whitespace(), "white space U+{point:04X}");
        let letter = within(&blocks, point) && (character.is_uppercase() || character.is_lowercase()) && std::iter::once(character).nfkc().eq(std::iter::once(character));
        assert_eq!(within(&HANDLE_LETTERS, point), letter, "letter U+{point:04X}");
    }
}

#[test]
fn the_handle_alphabet_spells_only_nfc() {
    let members: Vec<char> = (0..=0x10FFFFu32).filter_map(char::from_u32).filter(|character| normalize_handle(&format!("a{character}a")).is_some_and(|handle| handle.display == format!("a{character}a"))).collect();
    assert_eq!(members.len(), 681 + 10 + 1 + 4);
    for &member in &members {
        assert!(is_nfc(&member.to_string()), "U+{:04X}", u32::from(member));
    }
    let mut pair = String::new();
    for &first in &members {
        for &second in &members {
            pair.clear();
            pair.push(first);
            pair.push(second);
            assert!(is_nfc(&pair), "U+{:04X} U+{:04X}", u32::from(first), u32::from(second));
        }
    }
}

#[test]
fn handle_streams_are_named_by_the_hex_of_the_key_and_back() {
    assert_eq!(handle_actor_id("ada"), "616461");
    assert_eq!(handle_actor_id("jürgen müller"), "6ac3bc7267656e206dc3bc6c6c6572");
    assert_eq!(handle_key_of(&handle_actor_id("groß straße")).as_deref(), Some("groß straße"));
    for refused in ["", "6", "6G", "C3", "c3", "c328", "ff", "616461 "] {
        assert_eq!(handle_key_of(refused), None, "{refused:?}");
    }
}

#[test]
fn ids_are_32_lowercase_hex_and_commands_and_queries_are_held_to_them() {
    let id = "0123456789abcdef0123456789abcdef";
    assert!(is_id(id));
    for refused in ["0123456789ABCDEF0123456789ABCDEF", &id[1..], &format!("{id}0"), &format!("{id}\n"), &format!(" {}", &id[1..]), &"g".repeat(32), "", "enroll:architecture:roster:1"] {
        assert!(!is_id(refused), "{refused:?}");
    }
    let start = |run: &str, quiz: &str, challenge: Challenge, at: u64| Command::StartRun { origin: None, id: id.to_string(), learner: id.to_string(), run: run.to_string(), quiz: quiz.to_string(), challenge, at };
    for challenge in CHALLENGES {
        assert_eq!(command_rejection(&start(id, "cooling-basics", challenge, 0)), None);
        assert_eq!(command_rejection(&start(id, "cooling-basics", challenge, MAX_TIMESTAMP)), None);
        assert_eq!(command_rejection(&start(id, "cooling-basics", challenge, MAX_TIMESTAMP + 1)), Some(Rejection::IdInvalid));
        assert_eq!(command_rejection(&start("run-1", "cooling-basics", challenge, 0)), Some(Rejection::IdInvalid));
        assert_eq!(command_rejection(&start(id, "Cooling", challenge, 0)), Some(Rejection::IdInvalid));
    }
    assert_eq!(command_rejection(&Command::SubmitRun { id: "x".repeat(4096), learner: id.to_string(), run: id.to_string() }), Some(Rejection::IdInvalid));
    let record = |run: &str, task: &str, at: u64| Command::RecordAnswer { id: id.to_string(), learner: id.to_string(), run: run.to_string(), task: task.to_string(), answer: Answer::Sorting(SortingAnswer { order: Vec::new(), guesses: None }), at };
    let open = |learner: &str, run: &str, task: &str| Command::OpenTask { id: id.to_string(), learner: learner.to_string(), run: run.to_string(), task: task.to_string(), at: 0 };
    assert_eq!((command_rejection(&record(id, "loads", MAX_TIMESTAMP)), command_rejection(&open(id, id, "loads"))), (None, None));
    assert_eq!(command_rejection(&record(id, "../loads", 0)), Some(Rejection::IdInvalid));
    for beyond in [MAX_TIMESTAMP + 1, u64::MAX] {
        let opening = Command::OpenTask { id: id.to_string(), learner: id.to_string(), run: id.to_string(), task: "loads".to_string(), at: beyond };
        assert_eq!((command_rejection(&record(id, "loads", beyond)), command_rejection(&opening)), (Some(Rejection::IdInvalid), Some(Rejection::IdInvalid)), "an instant beyond a safe integer: {beyond}");
    }
    for refused in [open(id, id, "../loads"), open(id, id, ""), open(id, "run-1", "loads"), open("ada", id, "loads"), Command::OpenTask { id: "1".to_string(), learner: id.to_string(), run: id.to_string(), task: "loads".to_string(), at: 5 }] {
        assert_eq!(command_rejection(&refused), Some(Rejection::IdInvalid), "{refused:?}");
    }
    for malformed in [
        serde_json::json!({"type": "start-run", "id": id, "learner": id, "run": id, "quiz": "cooling"}),
        serde_json::json!({"type": "start-run", "id": id, "learner": id, "run": id, "quiz": "cooling", "challenge": "extreme", "at": 0}),
        serde_json::json!({"type": "start-run", "id": id, "learner": id, "run": id, "quiz": "cooling", "challenge": "hard"}),
        serde_json::json!({"type": "start-run", "id": id, "learner": id, "run": id, "quiz": "cooling", "challenge": "hard", "at": -1}),
        serde_json::json!({"type": "open-task", "id": id, "learner": id, "run": id, "task": "loads"}),
        serde_json::json!({"type": "open-task", "id": id, "learner": id, "run": id, "task": "loads", "at": -1}),
        serde_json::json!({"type": "open-task", "id": id, "learner": id, "run": id, "task": "loads", "at": 1.5}),
        serde_json::json!({"type": "record-answer", "id": id, "learner": id, "run": id, "task": "loads", "answer": {"kind": "sorting", "order": []}}),
        serde_json::json!({"type": "record-answer", "id": id, "learner": id, "run": id, "task": "loads", "answer": {"kind": "sorting", "order": []}, "at": "now"}),
    ] {
        assert!(serde_json::from_value::<Command>(malformed.clone()).is_err(), "a malformed command is never decoded: {malformed}");
    }
    let board = |quiz: Option<&str>, learner: Option<&str>| Query::Leaderboard { period: LeaderboardPeriod::Weekly, quiz: quiz.map(str::to_string), learner: learner.map(str::to_string) };
    assert_eq!(query_rejection(&board(None, None)), None);
    assert_eq!(query_rejection(&board(Some("cooling-basics"), Some(id))), None);
    assert_eq!(query_rejection(&board(None, Some("0d07d623"))), Some(Rejection::IdInvalid));
    assert_eq!(query_rejection(&board(Some("Cooling"), Some(id))), Some(Rejection::IdInvalid));
    assert_eq!(query_rejection(&Query::Run { run: id.to_uppercase() }), Some(Rejection::IdInvalid));
    assert_eq!(query_rejection(&Query::Crowd { quiz: "Cooling".to_string() }), Some(Rejection::IdInvalid));
    assert_eq!(query_rejection(&Query::Handle { handle: " Ada ".to_string() }), None);
    assert_eq!(query_rejection(&Query::Handle { handle: "A\u{200b}da".to_string() }), Some(Rejection::HandleInvalid));
}

#[test]
fn shared_identity_shapes_of_the_python_reference_hold() {
    use course_schema::testkit::{assert_close, entries, fixture, json, typed};
    let vectors = fixture("identity-shapes");
    assert!(!entries(&vectors["handles"]).is_empty() && !entries(&vectors["shapes"]).is_empty());
    for vector in entries(&vectors["handles"]) {
        let normalized = normalize_handle(vector["handle"].as_str().unwrap_or_default()).map(|handle| serde_json::json!({ "display": handle.display, "key": handle.key, "actor": handle_actor_id(&handle.key) }));
        assert_close(&format!("handles/{}", vector["id"]), &normalized.unwrap_or(serde_json::Value::Null), &vector["expected"]);
    }
    for vector in entries(&vectors["shapes"]) {
        let rejection = if vector["definition"] == "Command" { command_rejection(&typed::<Command>(&vector["document"])) } else { query_rejection(&typed::<Query>(&vector["document"])) };
        assert_close(&format!("shapes/{}", vector["id"]), &json(&rejection), &vector["expected"]);
    }
}

#[test]
fn course_aggregate_owns_quiz_components() {
    use course_schema::testkit::{assert_close, fixture, json, typed};
    let vector = fixture("course-model");
    let course = typed::<Course>(&vector["course"]);
    let quizzes = typed::<Vec<Quiz>>(&vector["quizzes"]);
    assert_eq!(json(&course_issues(&course, &quizzes)), vector["expected"]["courseIssues"]);
    assert_eq!(json(&quiz_issues(&quizzes[0])), vector["expected"]["quizIssues"]);
    assert_close("course-model/course", &json(&typed::<Course>(&vector["course"])), &vector["course"]);
    let view = crate::views::course_view(&course, &quizzes);
    assert!(course_view_issues(&view).is_empty());
    assert_eq!(view.topics.as_ref().unwrap()[0].quizzes, vec!["warmup"]);
}

#[test]
fn localized_printable_assignments_share_the_language_neutral_cases() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/📝️assignments/🔣️.json")).unwrap();
    let mut document = course();
    document.topics = Some(vec![Topic { id: "sample-topic".to_string(), emoji: "📝".to_string(), title: text("Sample Topic"), quizzes: vec!["energy".to_string()] }]);
    let assignment: crate::schema::Assignment = serde_json::from_value(cases["valid"][0].clone()).unwrap();
    document.assignments = Some(vec![assignment.clone()]);
    assert!(course_issues(&document, &[quiz()]).is_empty());
    let view = crate::views::course_view(&document, &[quiz()]);
    assert_eq!(view.assignments, document.assignments);
    assert!(course_view_issues(&view).is_empty());
    for sample in cases["invalid"].as_array().unwrap() {
        let mut value = cases["valid"][0].clone();
        let pointer = sample.get("remove").unwrap_or(&sample["replace"]).as_str().unwrap();
        let (parent, key) = pointer.rsplit_once('/').unwrap();
        if sample.get("remove").is_some() { value.pointer_mut(parent).unwrap().as_object_mut().unwrap().remove(key); }
        else { value.pointer_mut(parent).unwrap()[key] = sample["value"].clone(); }
        let accepted = serde_json::from_value::<crate::schema::Assignment>(value).is_ok_and(|assignment| {
            document.assignments = Some(vec![assignment]);
            course_issues(&document, &[quiz()]).is_empty()
        });
        assert!(!accepted, "{}", sample["case"]);
    }
    document.assignments = Some(vec![assignment.clone(), assignment.clone()]);
    assert!(!course_issues(&document, &[quiz()]).is_empty());
    let mut unknown = assignment;
    unknown.topic = "unknown".to_string();
    document.assignments = Some(vec![unknown]);
    assert!(!course_issues(&document, &[quiz()]).is_empty());
}

#[test]
fn learning_clips_share_the_language_neutral_cases() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🎬️clips/🔣️.json")).unwrap();
    let mut document = course();
    document.topics = Some(vec![Topic { id: "sample-topic".to_string(), emoji: "🎬".to_string(), title: text("Sample Topic"), quizzes: vec!["energy".to_string()] }]);
    let valid: Vec<crate::schema::Clip> = cases["valid"].as_array().unwrap().iter().map(|clip| serde_json::from_value(clip.clone()).unwrap()).collect();
    assert!(valid[0].urls.is_none());
    for clip in &valid {
        document.clips = Some(vec![clip.clone()]);
        assert!(course_issues(&document, &[quiz()]).is_empty(), "{}", clip.id);
        let view = crate::views::course_view(&document, &[quiz()]);
        assert_eq!(view.clips, document.clips);
        assert!(course_view_issues(&view).is_empty());
        assert_eq!(serde_json::to_value(clip).unwrap(), cases["valid"].as_array().unwrap().iter().find(|value| value["id"] == clip.id.as_str()).unwrap().clone());
    }
    for sample in cases["invalid"].as_array().unwrap() {
        let mut value = cases["valid"][1].clone();
        let pointer = sample.get("remove").unwrap_or(&sample["replace"]).as_str().unwrap();
        let (parent, key) = pointer.rsplit_once('/').unwrap();
        if sample.get("remove").is_some() { value.pointer_mut(parent).unwrap().as_object_mut().unwrap().remove(key); }
        else { value.pointer_mut(parent).unwrap()[key] = sample["value"].clone(); }
        let accepted = serde_json::from_value::<crate::schema::Clip>(value).is_ok_and(|clip| {
            document.clips = Some(vec![clip]);
            course_issues(&document, &[quiz()]).is_empty()
        });
        assert!(!accepted, "{}", sample["case"]);
    }
    document.clips = Some(vec![valid[0].clone(), valid[0].clone()]);
    assert!(!course_issues(&document, &[quiz()]).is_empty());
    for id in ["energy", "sample-topic", "clips", "assignments", "board"] {
        let mut named = valid[0].clone();
        named.id = id.to_string();
        document.clips = Some(vec![named]);
        assert!(!course_issues(&document, &[quiz()]).is_empty(), "{id}");
    }
    let mut unknown = valid[0].clone();
    unknown.topic = "unknown".to_string();
    document.clips = Some(vec![unknown]);
    assert!(!course_issues(&document, &[quiz()]).is_empty());
}
