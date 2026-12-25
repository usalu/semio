// 🏠️ A step for session.ts: draws the reference house from an empty model for the visual review and takes the first picture. Takes minutes on a loaded machine.
await driver.house(); log(await driver.counts()); log("notes", driver.notes); await shot("house-light-1600");
