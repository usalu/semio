import sharp from "sharp";
const cases = {
  images: [],
  text: "<img src=https://example.invalid/x> Außen\n<script>throw 1</script>",
  pdf: "%PDF-1.7\n%envelope\n",
};
for (const [format, extension, mime] of [["png","png","image/png"],["jpeg","jpg","image/jpeg"],["webp","webp","image/webp"]]) {
  const width = 3, height = 2;
  const bytes = await sharp({ create: { width, height, channels: 3, background: "#124c89" } })[format]().toBuffer();
  cases.images.push({ name: "work." + extension, mime, width, height, bytes: bytes.toString("base64") });
}
console.log(JSON.stringify(cases, null, 2));
