const offlineError: Readonly<Record<string, string | undefined>> = {
  chromium: "net::ERR_INTERNET_DISCONNECTED",
  webkit: "WebKit encountered an internal error",
};

/** 🌐 Pairs a browser resource-console report with an observed offline request failure. */
export class OfflineResourceFailuresV1 {
  private readonly failure: string | undefined;
  private readonly requests = new Map<string, number>();
  private readonly reports: Array<{ url: string; text: string }> = [];

  constructor(engine: string, private readonly origin: string) {
    this.failure = Object.hasOwn(offlineError, engine) ? offlineError[engine] : undefined;
  }

  record(kind: "request" | "console", url: string, text: string | undefined): boolean {
    if (this.failure === undefined || !URL.canParse(url) || new URL(url).origin !== this.origin) return false;
    if (kind === "request") {
      if (text !== this.failure) return false;
      this.requests.set(url, (this.requests.get(url) ?? 0) + 1);
    } else {
      if (text !== `Failed to load resource: ${this.failure}`) return false;
      this.reports.push({ url, text });
    }
    return true;
  }

  finish(): string[] {
    const unmatched: string[] = [];
    for (const { url, text } of this.reports) {
      const remaining = this.requests.get(url) ?? 0;
      if (remaining === 0) unmatched.push(text);
      else this.requests.set(url, remaining - 1);
    }
    this.requests.clear();
    this.reports.length = 0;
    return unmatched;
  }
}
