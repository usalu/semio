/** 🔑️ The identity step: anonymous, pseudonym or name — never a password — and what that means, said plainly before
 * the choice.
 *
 * A pseudonym or name is public (the leaderboard, the others online) and is the whole key to its learner: whoever
 * enters it continues as that learner, on any device. An anonymous learner's key is this browser alone. The quizzes
 * and the leaderboard are for fun, and the others see what one answers. A handle is checked with the core's own
 * {@link normalizeHandle} before it leaves the device, and a refusal is explained by asking that same function about
 * the handle's parts — its length, each of its characters — so the explanation can never disagree with the proctor.
 *
 * @see ../../../../../🔨️modules/✅️validation/🟦️.ts — `normalizeHandle`, the handle policy of both cores
 */

import { useEffect, useId, useRef, useState, type FormEvent, type ReactElement } from "react";
import { HANDLE_INPUT_MAX, HANDLE_MAX, normalizeHandle, type Identity, type IdentityClaim, type Rejection } from "@semio-tech/course";
import { type CourseLabelKey, type CourseText } from "../../🌐️i18n/🟦️.ts";
import { BodyButton, CardIcon, Dialog, Notice, ProblemNote, ROW, type Problem } from "../../🪟️chrome/🟦️.tsx";
import { Badge, Icon, OverviewCardAction, Radio, RadioGroup, SharedBorderRow, SharedBorderRowCell, SharedBorderRowField, type IconName } from "@semio-tech/ui-react/chrome";
import type { CourseSession } from "../../🧭️session/🟦️.ts";
import { failureProblem, identityDraft, thrownProblem } from "../🟦️.tsx";

/** 🔬️ Why {@link normalizeHandle} refuses a handle: nothing to keep, too long (with its length in characters),
 * characters outside the policy (each once, in typed order), or no letter or digit. */
export type HandleFault = { readonly kind: "empty" } | { readonly kind: "long"; readonly length: number } | { readonly kind: "characters"; readonly characters: readonly string[] } | { readonly kind: "letter" };

const PROBE = "a";

/** 🧾️ The form attribute the row type does not name: the handle is checked by {@link handleFault}, not by the browser. */
const NO_VALIDATE = { noValidate: true };

/** 🏛️ The fault of a typed handle, `undefined` when the core accepts it. Every answer comes from {@link normalizeHandle}
 * itself: a character is white space when the core collapses it between two letters and refused when the core refuses
 * it beside a letter; the length is that of the handle as the core would keep it (as typed when even that is too long
 * to be read). */
export function handleFault(typed: string): HandleFault | undefined {
  const handle = typed.normalize("NFC");
  if (normalizeHandle(handle) !== undefined) return undefined;
  const characters = [...handle];
  const spaces = new Set(characters.filter((character) => normalizeHandle(`${PROBE}${character}${PROBE}`)?.display === `${PROBE} ${PROBE}`));
  const refused = [...new Set(characters.filter((character) => !spaces.has(character) && normalizeHandle(`${PROBE}${character}`) === undefined))];
  if (refused.length > 0) return { kind: "characters", characters: refused };
  const words = characters
    .map((character) => (spaces.has(character) ? " " : character))
    .join("")
    .split(" ")
    .filter((word) => word !== "");
  if (words.length === 0) return { kind: "empty" };
  const length = [...words.join(" ")].length;
  if (characters.length > HANDLE_INPUT_MAX) return { kind: "long", length: characters.length };
  return length > HANDLE_MAX ? { kind: "long", length } : { kind: "letter" };
}

const INVISIBLE = /^[\p{C}\p{Z}\p{M}]$/u;
const SHOWN_CHARACTERS = 8;

function shownCharacter(character: string): string {
  return INVISIBLE.test(character) ? `U+${character.codePointAt(0)!.toString(16).toUpperCase().padStart(4, "0")}` : `“${character}”`;
}

/** ✉️ A {@link HandleFault} in words: what exactly is wrong and what is allowed instead. */
export function handleFaultMessage(fault: HandleFault, text: CourseText): string {
  switch (fault.kind) {
    case "empty":
      return text("course.identity.handleEmpty");
    case "long":
      return text("course.identity.handleLong", { length: fault.length });
    case "characters":
      return text("course.identity.handleCharacters", { characters: `${fault.characters.slice(0, SHOWN_CHARACTERS).map(shownCharacter).join(" ")}${fault.characters.length > SHOWN_CHARACTERS ? " …" : ""}` });
    case "letter":
      return text("course.identity.handleLetter");
  }
}

/** 🪪️ The three ways to appear, with the icon and the words each is shown with. */
export const IDENTITY_KINDS: readonly { readonly kind: Identity["kind"]; readonly icon: IconName; readonly label: CourseLabelKey; readonly hint: CourseLabelKey; readonly recommended?: true }[] = [
  { kind: "anonymous", icon: "eye-off", label: "course.identity.anonymous", hint: "course.identity.anonymousHint" },
  { kind: "pseudonym", icon: "smile", label: "course.identity.pseudonym", hint: "course.identity.pseudonymHint", recommended: true },
  { kind: "name", icon: "user", label: "course.identity.name", hint: "course.identity.nameHint" },
];

/** 🔘️ The three identity choices as one group of square-radio cells on one hairline: what a learner picks before anything is typed, the recommended one tagged with a chip. The home card, the profile of a signed-out learner and the first step of the dialog show this one group. */
export function IdentityChoices(props: { readonly scope: string; readonly kind: Identity["kind"]; readonly text: CourseText; readonly onChange: (kind: Identity["kind"]) => void }): ReactElement {
  const { scope, kind, text } = props;
  return (
    <RadioGroup {...ROW} framed={false} name={`${scope}-kind`} aria-label={text("course.identity.kind")} value={kind} onValueChange={(chosen) => props.onChange(chosen as Identity["kind"])} data-slot="identity-choices">
      {IDENTITY_KINDS.map((option) => (
        <Radio
          key={option.kind}
          value={option.kind}
          icon={<Icon icon={option.icon} size={16} />}
          label={<span className="course-identity-label-row">{text(option.label)}{option.recommended === true ? <Badge text={text("course.identity.recommended")} /> : null}</span>}
          description={text(option.hint)}
        />
      ))}
    </RadioGroup>
  );
}

/** 📣️ What it means to be public, said once in two short paragraphs, as one cell. */
export function IdentityPublicNotice(props: { readonly text: CourseText; readonly id?: string }): ReactElement {
  return (
    <Notice cell tone="info" icon="info" id={props.id}>
      <p className="m-0">{props.text("course.identity.publicShown")}</p>
      <p className="m-0">{props.text("course.identity.publicKey")}</p>
    </Notice>
  );
}

/** 🖊️ The rejections that are about the handle a learner typed; every other failure leaves the field valid. */
const HANDLE_REJECTIONS: ReadonlySet<Rejection> = new Set<Rejection>(["handle-invalid", "handle-claimed"]);

/** 🧭️ The steps of the dialog: choose how to appear, enter the handle (pseudonym or name only), look at what will be public and sign in. */
export type IdentityStep = "choose" | "enter" | "confirm";

/** 🪪️ The identity dialog, one step at a time, never a password. A device that arrives with a choice already made (the home card's radio rows) opens at the step after it. A problem is announced as an alert; the handle field is marked invalid and described by it only when the problem is about the handle — not when the proctor refuses the sign-up for a reason of its own. */
export function IdentityScreen(props: { readonly session: CourseSession; readonly text: CourseText; readonly onDismiss?: () => void; readonly observed?: boolean }): ReactElement {
  const { session, text } = props;
  const scope = useId();
  const dismiss = props.onDismiss ?? (() => session.open({ screen: "home" }, true));
  const [drafted] = useState(() => identityDraft.peek());
  const [kind, setKind] = useState<Identity["kind"]>(drafted ?? "anonymous");
  const [step, setStep] = useState<IdentityStep>(drafted === undefined ? "choose" : drafted === "anonymous" ? "confirm" : "enter");
  const [handle, setHandle] = useState("");
  const [working, setWorking] = useState<AbortController | undefined>(undefined);
  const [problem, setProblem] = useState<Problem | undefined>(undefined);
  const [faulty, setFaulty] = useState(false);
  const input = useRef<HTMLInputElement>(null);
  useEffect(() => () => working?.abort(), [working]);
  useEffect(() => identityDraft.clear, []);
  const say = (said: Problem | undefined, typed = false): void => {
    setProblem(said);
    setFaulty(typed);
  };
  const named = kind !== "anonymous";
  const steps: readonly IdentityStep[] = named ? ["choose", "enter", "confirm"] : ["choose", "confirm"];
  const typed = handle.normalize("NFC");
  const shown = named ? typed.trim().replace(/\s+/gu, " ") : text("course.leaderboard.anonymous");

  const go = (to: IdentityStep): void => {
    say(undefined);
    setStep(to);
  };
  const submit = (event: FormEvent<HTMLElement>): void => {
    event.preventDefault();
    if (working !== undefined) return;
    if (step === "choose") return go(named ? "enter" : "confirm");
    if (step === "enter") {
      const fault = handleFault(typed);
      if (fault !== undefined) {
        say({ message: handleFaultMessage(fault, text) }, true);
        input.current?.focus();
        return;
      }
      return go("confirm");
    }
    const identity: IdentityClaim = named ? { kind, handle: typed } : { kind: "anonymous" };
    const controller = new AbortController();
    say(undefined);
    setWorking(controller);
    session
      .identify(identity, controller.signal)
      .then((failure) => {
        if (failure === undefined) return;
        const handleFailure = failure.kind === "rejected" && HANDLE_REJECTIONS.has(failure.rejection);
        if (handleFailure) setStep("enter");
        say(failureProblem(failure, text), handleFailure);
      })
      .catch((thrown: unknown) => say(thrownProblem(thrown, controller.signal, text)))
      .finally(() => setWorking((current) => (current === controller ? undefined : current)));
  };

  const errorId = `${scope}-error`;
  const ruleId = `${scope}-rule`;
  const last = step === "confirm";
  return (
    <Dialog
      id={`${scope}-title`}
      role="dialog"
      observed={props.observed}
      wide
      flush
      focusKey={step}
      describedBy={`${scope}-lead`}
      onEscape={dismiss}
      icon={<CardIcon icon="user" />}
      title={text("course.identity.title")}
      footerLeft={
        step === "choose" ? (
          <OverviewCardAction data-autofocus="" onClick={dismiss}><Icon icon="x" size="small" />{text("course.run.cancel")}</OverviewCardAction>
        ) : (
          <OverviewCardAction data-autofocus="" disabled={working !== undefined} onClick={() => go(step === "confirm" && named ? "enter" : "choose")}><Icon icon="chevron-left" size="small" />{text("course.nav.back")}</OverviewCardAction>
        )
      }
      footerRight={
        <OverviewCardAction primary type="submit" form={`${scope}-form`} disabled={working !== undefined}>
     {text(last ? "course.identity.signIn" : "course.identity.submit")}
    </OverviewCardAction>
      }
    >
      <SharedBorderRow as="form" framed={false} orientation="vertical" id={`${scope}-form`} onSubmit={submit} {...NO_VALIDATE} aria-busy={working !== undefined} data-step={step}>
        <SharedBorderRowCell data-slot="identity-progress" className="text-xs text-muted-foreground">
          {text("course.identity.progress", { current: steps.indexOf(step) + 1, total: steps.length })}
          <span aria-hidden="true" className="course-identity-steps">{steps.map((candidate, index) => <i key={candidate} data-current={candidate === step || undefined} data-done={index < steps.indexOf(step) || undefined} />)}</span>
        </SharedBorderRowCell>
        {step === "choose" ? (
          <>
            <SharedBorderRowCell id={`${scope}-lead`} className="m-0">{text("course.identity.lead")}</SharedBorderRowCell>
            <IdentityChoices scope={scope} kind={kind} text={text} onChange={(chosen) => { setKind(chosen); say(undefined); }} />
            <IdentityPublicNotice text={text} />
          </>
        ) : null}
        {step === "enter" ? (
          <>
            <SharedBorderRowCell id={`${scope}-lead`} className="m-0">{text(kind === "name" ? "course.identity.nameHint" : "course.identity.pseudonymHint")}</SharedBorderRowCell>
            <SharedBorderRowField htmlFor={`${scope}-handle`} label={text(kind === "name" ? "course.identity.handleName" : "course.identity.handlePseudonym")}>
              <input
                ref={input}
                id={`${scope}-handle`}
                type="text"
                value={handle}
                autoComplete={kind === "name" ? "name" : "nickname"}
                spellCheck={false}
                data-autofocus=""
                aria-invalid={faulty}
                aria-describedby={faulty ? `${errorId} ${ruleId}` : ruleId}
                onChange={(event) => setHandle(event.target.value)}
                className="course-identity-input"
              />
            </SharedBorderRowField>
            <SharedBorderRowCell id={ruleId} className="course-identity-note m-0">{text("course.identity.handleRule")}</SharedBorderRowCell>
          </>
        ) : null}
        {step === "confirm" ? (
          <>
            <SharedBorderRowCell id={`${scope}-lead`} className="course-identity-summary" data-slot="identity-summary">{text("course.identity.appearAs", { name: shown })}</SharedBorderRowCell>
            {named ? <IdentityPublicNotice text={text} /> : <Notice cell tone="info" icon="info"><p className="m-0">{text("course.identity.anonymousKeep")}</p></Notice>}
            <SharedBorderRowCell className="course-identity-note m-0">{text("course.identity.forFun")}</SharedBorderRowCell>
          </>
        ) : null}
        {problem === undefined ? null : <ProblemNote cell id={errorId} problem={problem} text={text} />}
        {working === undefined ? null : (
          <SharedBorderRowCell role="status" className="justify-between">
            {text("course.identity.working")}
            <BodyButton icon="x" onClick={() => working.abort()}>{text("course.run.cancel")}</BodyButton>
          </SharedBorderRowCell>
        )}
      </SharedBorderRow>
    </Dialog>
  );
}
