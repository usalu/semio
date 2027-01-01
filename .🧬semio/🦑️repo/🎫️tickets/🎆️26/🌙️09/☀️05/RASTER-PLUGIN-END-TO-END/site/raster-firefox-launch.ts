type Options = { headless: true; channel?: "moz-firefox" };

/** 🦊 Falls back for the pinned Firefox profile startup failure while keeping the same Playwright workflow. */
export async function launchRasterFirefox<T>(launch: (options: Options) => Promise<T>): Promise<T> {
  try {
    return await launch({ headless: true });
  } catch (failure) {
    if (!(failure instanceof Error && failure.message.includes("Could not find profile folder.") && failure.message.includes("-juggler-pipe"))) {
      throw failure;
    }
    console.log("Pinned Firefox profile startup failed. Trying the installed Mozilla Firefox channel.");
    try {
      return await launch({ headless: true, channel: "moz-firefox" });
    } catch (stockFailure) {
      throw new AggregateError([failure, stockFailure], "Firefox startup failed on both Playwright channels");
    }
  }
}
