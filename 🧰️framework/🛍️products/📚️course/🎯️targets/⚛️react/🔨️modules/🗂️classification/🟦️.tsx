/** 🗂️ Classification: every item goes into one category bin.
 *
 * Keyboard and screen readers use the category select of each item; pointer users drag an item onto a bin or back onto
 * the pool, or tap it and then the bin. Focus follows an item when it moves between bins, and only where it ends up is announced: a
 * closed select moves the item with every option the arrow keys pass. Categories with a profile show their spider
 * diagram over the task's axes. Items and bins show their icons before their labels. Items and bins are presence anchors, so the others' pointers land on the same item
 * wherever it sits on each sheet. An item stands on one line — its label on the left, its select on the right — wherever
 * its list is wide enough, and on two where it is not; the bins share the width in as many columns as fit, and a wide
 * task shows the pool beside them.
 *
 * Where the challenge hides the keys the categories have no descriptions and their diagrams show the shape of their
 * profiles only: every value is its share of its axis range, without units, ranges or numbers. On an easy run an item put
 * in a category that is not its own shows a question beside its label, which also describes its select, and never
 * says which of the two items it names is the wrong one: whether it is higher (or lower) than an item placed rightly on the
 * axis it misses most, or else whether it fits the profile it was given, with that profile's value on that axis; whether
 * it belongs with an item of another category it was put beside, or apart
 * from one of its own category it was put elsewhere; or else whether it belongs to the category it was given, with
 * that category's description. A task whose time is up shows its answer and takes no change: its selects are described by why, and say it again when the arrow keys try to
 * change them.
 *
 * @see ../../🎨️.css — `.course-classify`, `.course-chip`
 */

import { useId, type ReactElement } from "react";
import type { Category, ClassificationAnswer, Hint, SheetClassificationTask, SheetItem, Slug } from "@semio-tech/course";
import { ItemMockup } from "../🖥️mockup/🟦️.tsx";
import { localized, type CourseLocale, type CourseText } from "../🌐️i18n/🟦️.ts";
import { RadarChart, type RadarAxis } from "../🕸️radar/🟦️.tsx";
import { CELL, GROUP, IconLabel, LiveRegion, Rows, useAnnouncement } from "../🪟️chrome/🟦️.tsx";
import { DragGrip, Zone, HintNote, LockedNote, SELECT_ANNOUNCEMENT_DELAY_MS, SELECT_CLASS, describedBy, elementId, hintName, hintTerm, CarryDock, TouchHint, useCarry, useFocusAfterRender, useHintAnnouncement, type TaskViewProps } from "../🧩️task/🟦️.tsx";
import { PRESENCE_ANCHORS } from "../👥️presence/👁️view/🟦️.ts";
import { useGradualCount } from "../🧱️gradual-items/🟦️.ts";
import { formatNumber, withMinusSign, withUnit } from "../📏️quantity/🟦️.ts";

const POOL_ZONE = "pool";
const CATEGORY_ZONE = "category:";

/** ❓️ The question of a classification hint in `locale`, naming items and categories by their short forms
 * ({@link hintName}), items quoted, and axes as written mid-sentence ({@link hintTerm}): a profile hint asks whether
 * the item is higher (or lower) than another item on the axis
 * where it names one, else gives the assigned category's profile value on the axis with the axis unit and a true minus
 * sign; a category hint gives the category's description (its closing full stop dropped, since the question mark ends
 * the sentence) or nothing after the category when it has none. */
export function classificationHintText(task: SheetClassificationTask, hint: Hint, text: CourseText, locale: CourseLocale): string {
  const labelOf = (id: Slug): string => {
    const found = task.items.find((candidate) => candidate.id === id);
    return found === undefined ? id : hintName(found, locale);
  };
  const categoryOf = (id: Slug): Category | undefined => task.categories.find((category) => category.id === id);
  const named = (id: Slug): string => {
    const category = categoryOf(id);
    return category === undefined ? id : hintName(category, locale);
  };
  const item = labelOf(hint.item);
  switch (hint.kind) {
    case "profile": {
      const axis = task.axes?.find((candidate) => candidate.id === hint.axis);
      const axisName = axis === undefined ? hint.axis : hintTerm(axis, locale);
      if (hint.other !== undefined) return hint.above ? text("course.classification.above", { item, other: labelOf(hint.other), axis: axisName }) : text("course.classification.below", { item, other: labelOf(hint.other), axis: axisName });
      const value = categoryOf(hint.category)?.profile?.[hint.axis];
      return text("course.classification.fits", { item, category: named(hint.category), axis: axisName, value: value === undefined ? "" : withUnit(withMinusSign(formatNumber(value, locale)), axis?.unit ?? "") });
    }
    case "group":
      return hint.together ? text("course.classification.together", { item, other: labelOf(hint.other) }) : text("course.classification.apart", { item, other: labelOf(hint.other) });
    case "category": {
      const description = categoryOf(hint.category)?.description;
      return description === undefined ? text("course.classification.belongsBare", { item, category: named(hint.category) }) : text("course.classification.belongs", { item, category: named(hint.category), description: localized(description, locale).replace(/\.$/u, "") });
    }
    case "compare":
      return "";
  }
}

/** 🧺️ The classification interaction. */
export function ClassificationTaskView(props: TaskViewProps<SheetClassificationTask, ClassificationAnswer>): ReactElement {
  const { task, answer, onAnswer, text, locale, hints = [], locked = false } = props;
  const scope = useId();
  const shownCount = useGradualCount(task.items.length, task.id);
  const { announcement, announce } = useAnnouncement(SELECT_ANNOUNCEMENT_DELAY_MS);
  const focusAfterRender = useFocusAfterRender();
  const assignments = answer?.assignments ?? {};
  const itemLabel = (item: SheetItem): string => localized(item.label, locale);
  const categoryLabel = (id: Slug): string => localized(task.categories.find((category) => category.id === id)?.label ?? { en: id, de: id }, locale);
  const normalised = (task.axes ?? []).some((axis) => axis.unit === undefined || axis.min === undefined || axis.max === undefined);
  const axes: readonly RadarAxis[] = (task.axes ?? []).map((axis) => ({ id: axis.id, label: localized(axis.label, locale), unit: axis.unit ?? "", min: normalised ? 0 : (axis.min ?? 0), max: normalised ? 1 : (axis.max ?? 1) }));
  const asked = new Map(hints.flatMap((hint): [Slug, Hint][] => (hint.kind === "compare" ? [] : [[hint.item, hint]])));
  const hinted = useHintAnnouncement(hints, (hint: Hint) => classificationHintText(task, hint, text, locale), text);
  const lockedId = locked ? elementId(scope, "locked") : undefined;

  const assign = (item: SheetItem, category: Slug | undefined, refocus: boolean): void => {
    if (locked) return announce(text("course.task.locked"));
    if (assignments[item.id] === category) return;
    const next: Record<Slug, Slug> = { ...assignments };
    if (category === undefined) delete next[item.id];
    else next[item.id] = category;
    onAnswer({ kind: "classification", assignments: next });
    announce(category === undefined ? text("course.classification.released", { item: itemLabel(item) }) : text("course.classification.assigned", { item: itemLabel(item), category: categoryLabel(category) }));
    if (refocus) focusAfterRender(elementId(scope, item.id));
  };

  const carry = useCarry({
    locked,
    accepts: (_item, zone) => zone === POOL_ZONE || zone.startsWith(CATEGORY_ZONE),
    place: (id, zone) => {
      const item = task.items.find((candidate) => candidate.id === id);
      if (item !== undefined) assign(item, zone === POOL_ZONE ? undefined : zone.slice(CATEGORY_ZONE.length), false);
    },
    name: (id) => itemLabel(task.items.find((candidate) => candidate.id === id)!),
    announce,
    text,
  });

  const chip = (item: SheetItem): ReactElement => {
    const hint = asked.get(item.id);
    const hintId = hint === undefined ? undefined : elementId(scope, item.id, "hint");
    return (
      <li key={item.id} {...GROUP} data-orientation="horizontal" data-icon-host="" {...carry.item(item.id)} data-course-item={item.id} data-presence-anchor={PRESENCE_ANCHORS.item(item.id)} className="course-chip">
        <DragGrip title={text("course.classification.drag", { item: itemLabel(item) })} locked={locked} />
        <span {...CELL} className="course-row-label">
          <IconLabel icon={item.icon}>
            {itemLabel(item)}
          </IconLabel>
          {hint === undefined || hintId === undefined ? null : (
            <HintNote id={hintId} kind={hint.kind}>
              {classificationHintText(task, hint, text, locale)}
            </HintNote>
          )}
        </span>
        <select
          id={elementId(scope, item.id)}
          {...CELL}
          aria-label={text("course.classification.categoryFor", { item: itemLabel(item) })}
          aria-describedby={describedBy(hintId, lockedId)}
          aria-disabled={locked || undefined}
          value={assignments[item.id] ?? ""}
          onChange={(event) => assign(item, event.target.value === "" ? undefined : event.target.value, true)}
          className={SELECT_CLASS}
        >
          <option value="">{text("course.classification.unassigned")}</option>
          {task.categories.map((category) => (
            <option key={category.id} value={category.id}>
              {localized(category.label, locale)}
            </option>
          ))}
        </select>
        <ItemMockup item={item} locale={locale} />
      </li>
    );
  };

  const busy = shownCount < task.items.length ? true : undefined;
  const shown = new Set(task.items.slice(0, shownCount).map((item) => item.id));
  const pool = task.items.filter((item) => assignments[item.id] === undefined);
  const chips = "course-rows";
  return (
    <div {...GROUP} className="course-classify" {...carry.surface()}>
      <Zone data-course-drop={POOL_ZONE} aria-labelledby={elementId(scope, "pool")} className="course-pool" data-flush="">
        <h3 {...CELL} id={elementId(scope, "pool")} className="course-pool-head">
          {text("course.classification.pool")}
        </h3>
        {locked ? null : (
          <div {...CELL} className="course-carry-how course-touch-only">
            <TouchHint text={text} />
          </div>
        )}
        {pool.length === 0 ? (
          <p {...CELL} className="course-empty-line">{text("course.classification.poolEmpty")}</p>
        ) : (
          <Rows className={chips} aria-busy={busy}>{pool.filter((item) => shown.has(item.id)).map(chip)}</Rows>
        )}
      </Zone>
      <section {...GROUP} aria-labelledby={elementId(scope, "categories")} className="course-categories">
        <h3 id={elementId(scope, "categories")} className="course-pool-head course-categories-head">
          {text("course.classification.categories")}
        </h3>
        <div {...GROUP} className="course-bins">
          {task.categories.map((category) => {
            const members = task.items.filter((item) => assignments[item.id] === category.id);
            const label = localized(category.label, locale);
            return (
              <Zone key={category.id} data-course-drop={`${CATEGORY_ZONE}${category.id}`} data-presence-anchor={PRESENCE_ANCHORS.category(category.id)} aria-labelledby={elementId(scope, "category", category.id)} data-flush="">
                <h4 {...CELL} data-icon-host="" id={elementId(scope, "category", category.id)} className="course-bin-head">
                  <IconLabel icon={category.icon}>
                    {label}
                  </IconLabel>
                </h4>
                {category.description === undefined ? null : <p {...CELL} className="course-bin-text">{localized(category.description, locale)}</p>}
                {category.profile === undefined || axes.length === 0 ? null : (
                  <div {...CELL} className="course-bin-chart">
                    <RadarChart name={label} axes={axes} values={category.profile} normalised={normalised} text={text} locale={locale} />
                  </div>
                )}
                {members.length === 0 ? (
                  <p {...CELL} className="course-empty-line">{text("course.classification.binEmpty")}</p>
                ) : (
                  <Rows className={chips} aria-busy={busy}>{members.filter((item) => shown.has(item.id)).map(chip)}</Rows>
                )}
              </Zone>
            );
          })}
        </div>
      </section>
      {locked || carry.carrying === undefined ? null : (
        <CarryDock
          title={itemLabel(task.items.find((item) => item.id === carry.carrying)!)}
          places={[...task.categories.map((category) => ({ zone: `${CATEGORY_ZONE}${category.id}`, label: localized(category.label, locale) })), { zone: POOL_ZONE, label: text("course.classification.unassigned") }]}
          onPlace={(zone) => carry.put(carry.carrying!, zone)}
        />
      )}
      {lockedId === undefined ? null : <LockedNote id={lockedId} text={text} />}
      <LiveRegion announcement={announcement} />
      <LiveRegion announcement={hinted} />
    </div>
  );
}
