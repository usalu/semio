import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const formats = resolve("✏️s/🔌️plugins/📑️tender/formats");
const { writeXml } = await import(pathToFileURL(resolve(formats, "xml.ts")).href);
const fixture = JSON.parse(readFileSync(resolve(formats, "tests/gaeb-media.json"), "utf8"));
const tender = JSON.parse(readFileSync(resolve(formats, "tests/tender.json"), "utf8"));
const [first] = fixture.files;
const inline = `<image Type="image/png" Name="${first.name}">${fixture.base64}</image>`;
const block = `<Image Type="image/png" Encoding="base64">\n${fixture.base64.slice(0, 40)}\n${fixture.base64.slice(40)}\n</Image>`;
const xml = writeXml({ ...tender, tax: 0, items: tender.items.map((row) => ({ ...row, price: 0 })) }, "gaeb", "83")
  .replace(/<!--semio-tender-v2:[^\n]+-->\n/u, "")
  .replace("Install &lt;glass&gt;</span></p>", "Install &lt;glass&gt;</span>" + inline + "</p>")
  .replace("</Text></DetailTxt>", block + "</Text><attachment>https://example.invalid/glazing.pdf</attachment></DetailTxt>");
if (!xml.includes(inline) || !xml.includes(block)) throw Error("Fixture anchors missing");
writeFileSync(resolve(formats, "tests/gaeb-media.x83"), xml);
const pdfObjects = [
  "<< /Type /Catalog /Pages 2 0 R >>",
  "<< /Type /Pages /Count 1 /Kids [3 0 R] >>",
  "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 120 80] >>",
];
let pdfData = "%PDF-1.7\n";
const offsets = pdfObjects.map((object, i) => {
  const offset = pdfData.length;
  pdfData += (i + 1) + " 0 obj\n" + object + "\nendobj\n";
  return String(offset).padStart(10, "0") + " 00000 n \n";
});
const xref = pdfData.length;
pdfData += "xref\n0 4\n0000000000 65535 f \n" + offsets.join("") + "trailer\n<< /Size 4 /Root 1 0 R >>\nstartxref\n" + xref + "\n%%EOF\n";
const plan = Buffer.from(pdfData).toString("base64");
const row = "#Bild Plan.pdf".padStart(25).padEnd(74) + "0010A0";
const quantity = `<?xml version="1.0" encoding="UTF-8"?>
<GAEB xmlns="http://www.gaeb.de/GAEB_DA_XML/DA31/3.4">
  <GAEBInfo><Version>3.4</Version><VersDate>2026-09</VersDate><Date>2026-12-28</Date></GAEBInfo>
  <QtyDeterm>
    <QtyDetermInfo><MethodDescription>REB23003-2009</MethodDescription></QtyDetermInfo><DP>31</DP>
    <BoQ ID="boq">
      <RefBoQName>Works</RefBoQName>
      <BoQBkdn><Type>Item</Type><Length>4</Length><Num>Yes</Num></BoQBkdn>
      <BoQBody><Itemlist><Item ID="p1" RNoPart="0010">
        <QtyDeterm><QDetermItem><QTakeoff Row="${row}"/></QDetermItem></QtyDeterm>
      </Item></Itemlist></BoQBody>
      <CtlgAttachment>
        <Attachment><Name>Plan.pdf</Name><Text>Measurement plan</Text><Descrip>North elevation</Descrip><Type>pdf</Type><Data>${plan}</Data></Attachment>
        <Attachment><Name>Opened.png</Name><Text>Installation evidence</Text><Type>png</Type><Data>${fixture.base64}</Data></Attachment>
      </CtlgAttachment>
    </BoQ>
  </QtyDeterm>
</GAEB>
`;
writeFileSync(resolve(formats, "tests/gaeb-media.x31"), quantity);
