import fixture from "./mobile-candidate.json" with {type:"json"};
/** 📱️ Closed diagnostic matrix, independent of the desktop acceptance and promotion receipts. */
export const mobileCandidateCasesV1 = () => fixture.profiles.flatMap(profile => fixture.languages.map(language => Object.freeze({ ...profile, language })));
export const mobileCandidateLimitV1 = fixture.interaction;
