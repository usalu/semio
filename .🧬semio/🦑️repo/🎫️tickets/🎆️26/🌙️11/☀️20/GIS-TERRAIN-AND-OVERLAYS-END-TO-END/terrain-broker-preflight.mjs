/** 🎫️ Refuses a signed-space acceptance when this serve has no local broker session. */
export async function requireTerrainBrokerOfferV1(response) {
  if (!response.ok) throw new Error(`The local Dev session broker returned HTTP ${response.status}`);
  const answer = await response.json();
  if (answer?.offered !== true) throw new Error("This s serve has no local Dev broker session; the signed Space acceptance requires a configured Hub and an offered session.");
}
