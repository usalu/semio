/** 🔶️ The what learner allows tests of the 🐾️ pet companions suite. */
import { fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { type ReactElement } from "react";
import { describe, expect, it, vi } from "vitest";
import { type PetLayerProps } from "@semio-tech/pets-react";
import { PreferencesPanel, COURSE_LOCALES, localStore, memoryStorageOrigin, courseText, readPreferences, switchedPets, withPets, writePreferences, type PetChoice, type CoursePreferences, type CourseStep } from "@semio-tech/course-react";
import { PREFERENCES, Pets, fakeSource, fakeStage, motionPreference, settle, text } from "../../🪛️pet-companions-kit/🟦️.tsx";

/** 🔷 Registers the what learner allows tests of the 🐾️ pet companions suite. */
export function registerWhatLearnerAllowsTests(): void {
  describe("what the learner allows", () => {
    it("lets the pets answer clicks and be picked up until the learner says no, keeps that on the device, and never counts it as a choice of liveliness", () => {
      const origin = memoryStorageOrigin();
      const store = localStore(origin.tab(), "arch");
      expect(readPreferences(store)).toMatchObject({ petsPlay: true, petsChosen: false });
      for (const petsPlay of [false, true]) {
        writePreferences(store, { ...readPreferences(store), petsPlay });
        expect(readPreferences(localStore(origin.tab(), "arch"))).toMatchObject({ pets: "lively", petsChosen: false, petsPlay });
      }
      const before: readonly Record<string, unknown>[] = [{}, { petsPlay: "false" }, { petsPlay: null }, { petsPlay: 0 }, { petsPlay: true }];
      for (const stored of before) {
        store.write("preferences", stored);
        expect(readPreferences(store), JSON.stringify(stored)).toMatchObject({ petsPlay: true });
      }
      store.write("preferences", { petsPlay: false });
      expect(readPreferences(store)).toMatchObject({ petsPlay: false, petsChosen: false });
      expect(withPets(readPreferences(store), "lively")).toMatchObject({ pets: "lively", petsChosen: true, petsPlay: false });
      expect(withPets(readPreferences(store), switchedPets(false, "calm"))).toMatchObject({ pets: "off", petsPlay: false });
      expect(Object.keys(readPreferences(store)).filter((key) => /mischief/iu.test(key))).toEqual([]);
    });

    it("is one switch in both languages that changes only itself, off and disabled with the reason while the pets are off or still, and no switch lets the pets play with the page", async () => {
      const user = userEvent.setup();
      const words = {
        en: { play: "Pets react to clicks and can be picked up", resting: "Only calm and lively pets play." },
        de: { play: "Tierchen reagieren auf Klicks und lassen sich hochheben", resting: "Nur ruhige und lebhafte Tierchen spielen." },
      };
      for (const locale of COURSE_LOCALES) {
        const onChange = vi.fn();
        const panel = (preferences: CoursePreferences): ReactElement => <PreferencesPanel preferences={preferences} locale={locale} text={courseText(locale)} onChange={onChange} />;
        const { rerender, unmount } = render(panel(PREFERENCES));
        const play = (): HTMLButtonElement => screen.getByRole("button", { name: words[locale].play }) as HTMLButtonElement;
        const states = (): readonly boolean[] => [play().getAttribute("aria-pressed") === "true", play().disabled];
        expect(states()).toEqual([true, false]);
        expect(screen.queryByText(words[locale].resting)).toBeNull();
        expect(document.querySelector('[data-pets-allow]:not([data-pets-allow="play"])')).toBeNull();
        fireEvent.click(play());
        expect(onChange).toHaveBeenLastCalledWith({ ...PREFERENCES, petsPlay: false });
        rerender(panel({ ...PREFERENCES, petsPlay: false }));
        expect(states()).toEqual([false, false]);
        fireEvent.click(play());
        expect(onChange).toHaveBeenLastCalledWith({ ...PREFERENCES, petsPlay: true });
        for (const pets of ["off", "still"] as const) {
          onChange.mockClear();
          rerender(panel({ ...PREFERENCES, pets, petsChosen: true }));
          expect(states(), pets).toEqual([false, true]);
          const notes = screen.getAllByText(words[locale].resting);
          expect(notes, pets).toHaveLength(1);
          expect(play().getAttribute("aria-describedby"), pets).toBe(notes[0]!.id);
          await user.click(play());
          await user.keyboard(" ");
          expect(onChange, pets).not.toHaveBeenCalled();
        }
        rerender(panel({ ...PREFERENCES, pets: "lively", petsChosen: true }));
        expect(states()).toEqual([true, false]);
        expect(screen.queryByText(words[locale].resting)).toBeNull();
        unmount();
      }
    });

    it("is handed to the layer as it is while the pets are calm or lively, not at all while they are still, and in a run the same — the stage keeps a run quiet", async () => {
      const source = fakeSource();
      const { stage, handed } = fakeStage();
      const pets = (choice: PetChoice, play: boolean, step?: CourseStep): ReactElement => <Pets source={source} stage={stage} choice={choice} chosen play={play} step={step} />;
      const last = (): Pick<PetLayerProps, "mode" | "quiet" | "play"> => {
        const { mode, quiet, play } = handed.at(-1)!;
        return { mode, quiet, play };
      };
      const { rerender } = render(pets("calm", true));
      await settle();
      expect(last()).toEqual({ mode: "calm", quiet: false, play: true });
      rerender(pets("calm", false));
      expect(last()).toEqual({ mode: "calm", quiet: false, play: false });
      rerender(pets("lively", true));
      expect(last()).toEqual({ mode: "lively", quiet: false, play: true });
      rerender(pets("still", true));
      expect(last()).toEqual({ mode: "still", quiet: false, play: false });
      rerender(pets("calm", true, { screen: "run", run: "r1" }));
      expect(last()).toEqual({ mode: "calm", quiet: true, play: true });
      rerender(pets("lively", false, { screen: "run", run: "r1" }));
      expect(last()).toEqual({ mode: "lively", quiet: true, play: false });
      rerender(pets("lively", true, { screen: "results", run: "r1" }));
      expect(last()).toEqual({ mode: "lively", quiet: false, play: true });
      expect(handed.every((props) => props.mischief === undefined && props.props === undefined)).toBe(true);
      expect(new Set(handed.map((props) => props.ref)).size).toBe(1);
      expect(source).toHaveBeenCalledTimes(1);
    });

    it("lets calm pets keep playing on a device that asks for reduced motion", async () => {
      motionPreference(true);
      const { stage, handed } = fakeStage();
      render(
        <Pets source={fakeSource()} stage={stage} choice="calm">
          <PreferencesPanel preferences={PREFERENCES} locale="en" text={courseText("en")} onChange={() => undefined} />
        </Pets>,
      );
      await settle();
      expect(handed.at(-1)).toMatchObject({ mode: "calm", play: true });
      expect((screen.getByRole("button", { name: "Pets react to clicks and can be picked up" }) as HTMLButtonElement).disabled).toBe(false);
      expect(screen.queryByText("Only calm and lively pets play.")).toBeNull();
      expect(screen.getByRole("group", { name: "Play with the pets" })).not.toBeNull();
    });
  });
}
