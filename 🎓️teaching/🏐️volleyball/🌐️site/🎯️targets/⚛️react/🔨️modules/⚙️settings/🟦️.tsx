/** ⚙️ The settings page: every choice that makes the site fit its reader, kept locally.
 * Language has no default and is chosen once; theme, motion, contrast, text size, units and thumb side follow the device until the reader decides.
 * @see ../💾️persistence/🟦️.ts — where the choices are kept */
import { useState, type ReactElement } from "react";
import { useSite } from "../🧭️context/🟦️.tsx";
import { LANGUAGE_NAMES, LANGUAGES } from "../🌐️i18n/🟦️.ts";
import { Bar, Button, Note, PageFrame, Section, SectionTitle, Segmented, asCells } from "../🪟️chrome/🟦️.tsx";
import { type Preferences } from "../💾️persistence/🟦️.ts";

/** ⚙️ The settings page. */
export function SettingsPage(): ReactElement {
  const { t, store, preferences, language } = useSite();
  const [confirm, setConfirm] = useState(false);
  const patch = (next: Partial<Preferences>): void => store.dispatch({ type: "preferences-changed", patch: next });
  return (
    <PageFrame page="settings" title={t("settings.title")} lede={t("settings.lede")}>
      <Section aria-labelledby="settings-look">
        <SectionTitle id="settings-look">{t("settings.look")}</SectionTitle>
        <Segmented label={t("settings.language")} value={language} onChange={(chosen) => patch({ language: chosen })} options={LANGUAGES.map((option) => ({ value: option, label: LANGUAGE_NAMES[option], lang: option }))} />
        <Segmented label={t("settings.theme")} value={preferences.theme} onChange={(theme) => patch({ theme })} options={(["system", "light", "dark"] as const).map((value) => ({ value, label: t(`settings.theme.${value}`) }))} />
        <Segmented label={t("settings.contrast")} value={preferences.contrast} onChange={(contrast) => patch({ contrast })} options={(["system", "high"] as const).map((value) => ({ value, label: t(`settings.contrast.${value}`) }))} />
        <Segmented label={t("settings.textSize")} value={preferences.textSize} onChange={(textSize) => patch({ textSize })} options={(["normal", "large", "larger"] as const).map((value) => ({ value, label: t(`settings.textSize.${value}`) }))} />
      </Section>
      <Section aria-labelledby="settings-comfort">
        <SectionTitle id="settings-comfort">{t("settings.comfort")}</SectionTitle>
        <Segmented label={t("settings.motion")} value={preferences.motion} onChange={(motion) => patch({ motion })} options={(["system", "reduced", "full"] as const).map((value) => ({ value, label: t(`settings.motion.${value}`) }))} />
        <Segmented label={t("settings.units")} value={preferences.units} onChange={(units) => patch({ units })} options={[{ value: "m", label: t("settings.units.m") }, { value: "ft", label: t("settings.units.ft") }]} />
        <Segmented label={t("settings.hand")} value={preferences.hand} onChange={(hand) => patch({ hand })} options={[{ value: "right", label: t("settings.hand.right") }, { value: "left", label: t("settings.hand.left") }]} />
        <Segmented label={t("settings.layout")} value={preferences.layout} onChange={(layout) => patch({ layout })} options={(["auto", "3d", "2d", "split"] as const).map((value) => ({ value, label: t(`layout.${value}`) }))} />
      </Section>
      <Section aria-labelledby="settings-data">
        <SectionTitle id="settings-data">{t("settings.data")}</SectionTitle>
        <Note>{t("settings.clearBody")}</Note>
        <Bar>
          {asCells(confirm ? (
            <>
              <Button variant="primary" icon="check" onClick={() => { store.dispatch({ type: "everything-cleared" }); setConfirm(false); }}>{t("settings.clearConfirm")}</Button>
              <Button icon="x" onClick={() => setConfirm(false)}>{t("action.cancel")}</Button>
            </>
          ) : <Button icon="trash-2" onClick={() => setConfirm(true)}>{t("settings.clear")}</Button>)}
        </Bar>
      </Section>
    </PageFrame>
  );
}
