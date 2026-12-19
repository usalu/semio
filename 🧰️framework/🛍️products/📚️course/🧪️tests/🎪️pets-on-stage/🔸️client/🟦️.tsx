/** 🔸️ The client tests of the 🐾️ pet companions suite. */
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { type ReactElement } from "react";
import { beforeAll, describe, expect, it, vi } from "vitest";
import { COURSE_PET_KEEPOUTS, COURSE_PET_SURFACES, CourseApp, localStore, memoryStorageOrigin, readPreferences, writePreferences, type CoursePetsSource, type CoursePreferences } from "@semio-tech/course-react";
import { COURSE, PREFERENCES, motionPreference, named, settle } from "../../🪛️pet-companions-kit/🟦️.tsx";
import { NAMED, QUIET_PRESENCE, SAMPLE, TIMING, after, courseProctor } from "../🟠️harness/🟦️.tsx";

/** 🔹 Registers the client tests of the 🐾️ pet companions suite. */
export function registerClientTests(): void {
  describe("the client", () => {
    beforeAll(async () => {
      await import("@semio-tech/pets-react");
    }, 120_000);

    const client = (storage: ReturnType<ReturnType<typeof memoryStorageOrigin>["tab"]>, pets?: CoursePetsSource): ReactElement => {
      localStore(storage, COURSE.id).write("introduced", true);
      return <CourseApp proctor="" tenant={COURSE.id} presence={QUIET_PRESENCE} transport={() => courseProctor()} storage={storage} languages={["en"]} timing={TIMING} pets={pets} />;
    };
    const settings = async (): Promise<void> => {
      await waitFor(() => expect(document.querySelector('[data-course-grid="root"]')).not.toBeNull());
      if (window.location.hash !== "#prefs") fireEvent.click(screen.getByRole("link", { name: "Settings" }));
      await screen.findByRole("radiogroup", { name: "Pets" });
    };
    const app = (): HTMLElement => document.querySelector<HTMLElement>(".course-app")!;

    it("carries the choice, fetches the site's menagerie and the real layer, and lets go of both when pets are switched off", async () => {
      const origin = memoryStorageOrigin();
      const pets = vi.fn<CoursePetsSource>(async () => SAMPLE);
      render(client(origin.tab(), pets));
      await settings();
      expect(app().dataset.pets).toBe("lively");
      const shown = await waitFor(() => {
        const found = app().querySelector<HTMLElement>(".pet-layer");
        expect(found).not.toBeNull();
        return found!;
      });
      expect(pets).toHaveBeenCalledTimes(1);
      expect(app().hasAttribute("data-pets-lane"), "the lane is kept clear while the pets show").toBe(true);
      expect(shown.getAttribute("aria-hidden")).toBe("true");
      expect(shown).toBe(app().lastElementChild);
      expect(shown.querySelector("a, button, input, select, textarea, [tabindex]")).toBeNull();
      const parts = [...document.querySelectorAll<HTMLElement>(COURSE_PET_SURFACES)].filter((part) => part.closest("[inert]") === null);
      expect(parts, "the footer line is the only foothold").toEqual([app().querySelector(":scope > footer")]);
      expect([...document.querySelectorAll(COURSE_PET_KEEPOUTS)]).toContain(app().querySelector(":scope > header"));
      const group = screen.getByRole("radiogroup", { name: "Pets" });

      fireEvent.click(within(group).getByRole("radio", { name: "Off" }));
      expect(app().dataset.pets).toBe("off");
      expect(app().querySelector(".pet-layer")).toBeNull();
      expect(app().hasAttribute("data-pets-lane"), "the lane is given back with the pets").toBe(false);
      expect(after(group)?.textContent ?? "").not.toMatch(NAMED);
      expect(readPreferences(localStore(origin.tab(), COURSE.id)).pets).toBe("off");

      fireEvent.click(within(group).getByRole("radio", { name: "Still" }));
      expect(app().dataset.pets).toBe("still");
      expect(app().querySelector(".pet-layer")).not.toBeNull();
      expect(pets).toHaveBeenCalledTimes(1);
    });

    it("keeps a switch on the footer of every screen that hides the pets and brings them back as lively as they were", async () => {
      const origin = memoryStorageOrigin();
      render(client(origin.tab(), async () => SAMPLE));
      await settings();
      await waitFor(() => expect(app().querySelector(".pet-layer")).not.toBeNull());
      const footer = app().querySelector<HTMLElement>(":scope > footer")!;
      const box = within(footer).getByRole("button", { name: "Show pets" }) as HTMLButtonElement;
      expect(box.getAttribute("aria-pressed")).toBe("true");
      expect(box.closest("nav")).toBeNull();
      expect(within(footer).getAllByRole("button").map((button) => button.textContent)).toEqual(["Pets", "Privacy"]);
      fireEvent.click(within(screen.getByRole("radiogroup", { name: "Pets" })).getByRole("radio", { name: "Lively" }));
      expect(app().dataset.pets).toBe("lively");

      fireEvent.click(box);
      expect(box.getAttribute("aria-pressed")).toBe("false");
      expect(app().dataset.pets).toBe("off");
      expect(app().querySelector(".pet-layer")).toBeNull();
      expect(within(screen.getByRole("radiogroup", { name: "Pets" })).getByRole("radio", { name: "Off" }).getAttribute("aria-checked")).toBe("true");
      expect(readPreferences(localStore(origin.tab(), COURSE.id))).toMatchObject({ pets: "off", petsLiveliness: "lively" });

      fireEvent.click(box);
      expect(box.getAttribute("aria-pressed")).toBe("true");
      expect(app().dataset.pets).toBe("lively");
      expect(app().querySelector(".pet-layer")).not.toBeNull();
      expect(readPreferences(localStore(origin.tab(), COURSE.id))).toMatchObject({ pets: "lively", petsLiveliness: "lively" });
    });

    it("starts lively on a device that asks for reduced motion, and keeps a later choice for the next visit", async () => {
      motionPreference(true);
      const origin = memoryStorageOrigin();
      const stored = (): CoursePreferences => readPreferences(localStore(origin.tab(), COURSE.id));
      const row = (): HTMLElement => screen.getByRole("radiogroup", { name: "Pets" });
      const pressed = (): (string | null)[] => within(row()).getAllByRole("radio").filter((button) => button.getAttribute("aria-checked") === "true").map((button) => button.textContent?.trim() ?? null);
      const first = render(client(origin.tab(), async () => SAMPLE));
      await settings();
      await waitFor(() => expect(app().querySelector(".pet-layer")).not.toBeNull());
      expect(app().dataset.pets).toBe("lively");
      expect(app().dataset.iconMotion).toBe("on");
      expect(pressed()).toEqual(["Lively"]);
      expect(screen.getByRole("button", { name: "Animate icons" }).getAttribute("aria-pressed")).toBe("true");

      fireEvent.click(within(screen.getByRole("radiogroup", { name: "Theme" })).getByRole("radio", { name: "Dark" }));
      fireEvent.click(screen.getByRole("button", { name: "Animate icons" }));
      expect(stored()).toMatchObject({ theme: "dark", animateIcons: false, iconsChosen: true, pets: "lively", petsLiveliness: "lively", petsChosen: false });
      expect(app().dataset.pets).toBe("lively");
      expect(app().dataset.iconMotion).toBe("off");

      fireEvent.click(within(row()).getByRole("radio", { name: "Calm" }));
      expect(app().dataset.pets).toBe("calm");
      expect(pressed()).toEqual(["Calm"]);
      expect(app().querySelector(".pet-layer")).not.toBeNull();
      expect(stored()).toMatchObject({ theme: "dark", pets: "calm", petsLiveliness: "calm", petsChosen: true });

      first.unmount();
      render(client(origin.tab(), async () => SAMPLE));
      await settings();
      await waitFor(() => expect(app().querySelector(".pet-layer")).not.toBeNull());
      expect(app().dataset.pets).toBe("calm");
      expect(pressed()).toEqual(["Calm"]);
      expect(app().dataset.iconMotion).toBe("off");
    });

    it("counts the switch as a choice: it hides the lively pets and brings them back as lively as they were", async () => {
      motionPreference(true);
      const origin = memoryStorageOrigin();
      const stored = (): CoursePreferences => readPreferences(localStore(origin.tab(), COURSE.id));
      render(client(origin.tab(), async () => SAMPLE));
      await settings();
      await waitFor(() => expect(app().querySelector(".pet-layer")).not.toBeNull());
      const box = within(app().querySelector<HTMLElement>(":scope > footer")!).getByRole("button", { name: "Show pets" }) as HTMLButtonElement;
      expect(box.getAttribute("aria-pressed")).toBe("true");
      expect(app().dataset.pets).toBe("lively");

      fireEvent.click(box);
      expect(box.getAttribute("aria-pressed")).toBe("false");
      expect(app().dataset.pets).toBe("off");
      expect(app().querySelector(".pet-layer")).toBeNull();
      expect(stored()).toMatchObject({ pets: "off", petsLiveliness: "lively", petsChosen: true });

      fireEvent.click(box);
      expect(box.getAttribute("aria-pressed")).toBe("true");
      expect(app().dataset.pets).toBe("lively");
      expect(app().querySelector(".pet-layer")).not.toBeNull();
      expect(within(screen.getByRole("radiogroup", { name: "Pets" })).getByRole("radio", { name: "Lively" }).getAttribute("aria-checked")).toBe("true");
      expect(stored()).toMatchObject({ pets: "lively", petsLiveliness: "lively", petsChosen: true });
    });

    it("keeps a liveliness that was stored without the word that the learner chose it, including on a device that asks for reduced motion", async () => {
      const prefer = motionPreference(true);
      const origin = memoryStorageOrigin();
      localStore(origin.tab(), COURSE.id).write("preferences", { theme: "dark", pets: "lively", petsLiveliness: "lively" });
      render(client(origin.tab(), async () => SAMPLE));
      await settings();
      await waitFor(() => expect(app().querySelector(".pet-layer")).not.toBeNull());
      expect(app().dataset.pets).toBe("lively");
      prefer(false);
      expect(app().dataset.pets).toBe("lively");
      prefer(true);
      fireEvent.click(within(screen.getByRole("radiogroup", { name: "Pets" })).getByRole("radio", { name: "Still" }));
      expect(app().dataset.pets).toBe("still");
      expect(readPreferences(localStore(origin.tab(), COURSE.id))).toMatchObject({ theme: "dark", pets: "still", petsLiveliness: "still", petsChosen: true });
    });

    it("fetches nothing for a learner who switched the pets off", async () => {
      const origin = memoryStorageOrigin();
      writePreferences(localStore(origin.tab(), COURSE.id), { ...PREFERENCES, pets: "off" });
      const pets = vi.fn<CoursePetsSource>(async () => SAMPLE);
      render(client(origin.tab(), pets));
      await settings();
      await settle();
      expect(app().dataset.pets).toBe("off");
      expect(pets).not.toHaveBeenCalled();
      expect(document.querySelector(".pet-layer")).toBeNull();
      expect(app().hasAttribute("data-pets-lane")).toBe(false);
    });

    it("keeps the lane clear from the first paint on, before the pets came, and for as long as the learner wants them — so nothing moves when they arrive", async () => {
      const origin = memoryStorageOrigin();
      const arrival = Promise.withResolvers<typeof SAMPLE>();
      render(client(origin.tab(), () => arrival.promise));
      await settings();
      expect(app().dataset.pets).toBe("lively");
      expect(document.querySelector(".pet-layer"), "the pets have not come").toBeNull();
      expect(app().hasAttribute("data-pets-lane"), "the lane is kept before they come").toBe(true);
      arrival.resolve(SAMPLE);
      await waitFor(() => expect(app().querySelector(".pet-layer")).not.toBeNull());
      expect(app().hasAttribute("data-pets-lane")).toBe(true);
    });

    it("carries the choice on a site without pets, and shows none", async () => {
      render(client(memoryStorageOrigin().tab()));
      await settings();
      await settle();
      expect(app().dataset.pets).toBe("lively");
      expect(document.querySelector(".pet-layer")).toBeNull();
      expect(app().hasAttribute("data-pets-lane"), "a site without pets keeps no lane").toBe(false);
      expect(after(screen.getByRole("radiogroup", { name: "Pets" }))?.textContent ?? "").not.toMatch(NAMED);
      expect(screen.queryByRole("button", { name: "Show pets" })).toBeNull();
    });

    it("plays with the pets of the real layer from the settings, and keeps what the learner allows for the next visit", async () => {
      const origin = memoryStorageOrigin();
      const stored = (): CoursePreferences => readPreferences(localStore(origin.tab(), COURSE.id));
      const first = render(client(origin.tab(), async () => SAMPLE));
      await settings();
      const play = await screen.findByRole("group", { name: "Play with the pets" }, { timeout: 10_000 });
      const pets = within(play).getAllByRole("group");
      const known = SAMPLE.species.map((entry) => entry.name.en);
      expect(pets.length).toBeGreaterThan(0);
      for (const pet of pets) expect(known).toContain(named(pet));
      fireEvent.click(within(pets[0]!).getByRole("button", { name: "Hello" }));
      expect(within(play).getByRole("status").textContent).toBe(`${named(pets[0]!)} says hello.`);
      fireEvent.click(within(pets[0]!).getByRole("button", { name: "Toss" }));
      expect(within(play).getByRole("status").textContent).toBe(`${named(pets[0]!)} is tossed up.`);

      fireEvent.click(screen.getByRole("button", { name: "Pets react to clicks and can be picked up" }));
      expect(screen.queryByRole("group", { name: "Play with the pets" })).toBeNull();
      expect(stored()).toMatchObject({ pets: "lively", petsChosen: false, petsPlay: false });
      expect(screen.queryByRole("button", { name: "Pets may play with the page" })).toBeNull();
      expect(app().querySelector(".pet-layer")).not.toBeNull();

      first.unmount();
      render(client(origin.tab(), async () => SAMPLE));
      await settings();
      await waitFor(() => expect(app().querySelector(".pet-layer")).not.toBeNull());
      expect(screen.getByRole("button", { name: "Pets react to clicks and can be picked up" }).getAttribute("aria-pressed")).toBe("false");
      fireEvent.click(screen.getByRole("button", { name: "Pets react to clicks and can be picked up" }));
      expect(await screen.findByRole("group", { name: "Play with the pets" })).not.toBeNull();
      expect(stored()).toMatchObject({ petsPlay: true, petsChosen: false });
    });
  });
}
