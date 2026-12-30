const { readFileSync, writeFileSync } = require("node:fs");
const { join } = require("node:path");

const [image, lift] = process.argv.slice(2);
if (!image || !lift) throw Error("Provide the live image and graph lift owners");
const release = readFileSync(join(__dirname, "🗑️generated", "rel18-run.log"), "utf8");
if (/building in lane|Compiling |admitted command: 1 job\(s\), 5120 MB/u.test(release)) {
  throw Error("The current capture already owns compiler inputs");
}
const regression = [
  "    #[test]",
  "    fn native_sample_lift_keeps_the_owned_buffer_after_validation() {",
  "        use crate::standards::v1_7::subsets::base::schema::graph_source::GraphSource;",
  "",
  "        let dict = [",
  '            PdfDictEntry::new("Type", PdfObject::name("XObject")),',
  '            PdfDictEntry::new("Subtype", PdfObject::name("Image")),',
  '            PdfDictEntry::new("ColorSpace", PdfObject::name("DeviceRGB")),',
  '            PdfDictEntry::new("Width", PdfObject::Int(2)),',
  '            PdfDictEntry::new("Height", PdfObject::Int(2)),',
  '            PdfDictEntry::new("BitsPerComponent", PdfObject::Int(8)),',
  "        ];",
  "        let filters = [PdfStreamFilter::Flate { predictor: None }];",
  "        let samples = [255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255];",
  "        let data = samples.to_vec();",
  "        let backing = data.as_ptr();",
  "        let mut source = GraphSource::new(&[]);",
  '        let image = lift_image("Im1", &dict, data, &filters, &mut source, &mut |_| None, &mut |_| None).unwrap();',
  '        let PdfImageBody::Samples { packed } = image.body else { panic!("small image must retain samples") };',
  "        assert_eq!(packed.as_ptr(), backing);",
  "        assert_eq!(packed, samples);",
  '        assert!(lift_image("Im2", &dict, samples[..11].to_vec(), &filters, &mut source, &mut |_| None, &mut |_| None).is_err());',
  "    }",
  "",
].join("\n");
const tests = "    const ONE: CosGrant = CosGrant { work: 1, allocation_bytes: 64, release_bytes: 64 };";
const changes = [
  [image, 'pub fn lift_image(id: &str, dict: &[PdfDictEntry], data: &[u8], filters:', 'pub fn lift_image(id: &str, dict: &[PdfDictEntry], data: Vec<u8>, filters:'],
  [image, 'snapshot::stream_bytes(data), filters: Vec::new()', 'snapshot::stream_bytes(&data), filters: Vec::new()'],
  [image, 'snapshot::stream_bytes(data),filters:filters.to_vec()', 'snapshot::stream_bytes(&data),filters:filters.to_vec()'],
  [image, 'lift_image(id, &dict, &data.to_vec_owner(), &filters,', 'lift_image(id, &dict, data.to_vec_owner(), &filters,'],
  [image, 'sampled_artifact_reference(dict,data,filters)?', 'sampled_artifact_reference(dict,&data,filters)?'],
  [image, 'admit_packed_samples(image.width,image.height,image.components(),image.depth(),data.to_vec())?', 'admit_packed_samples(image.width,image.height,image.components(),image.depth(),data)?'],
  [image, tests, regression + "\n" + tests],
  [lift, 'lift_image(&id, dict, &data.to_vec_owner(), filters,', 'lift_image(&id, dict, data.to_vec_owner(), filters,'],
];
const originals = new Map([image, lift].map(path => [path, readFileSync(path, "utf8")]));
const outputs = new Map(originals);
for (const [path, before, after] of changes) {
  const value = outputs.get(path);
  const position = value.indexOf(before);
  if (position < 0 || position !== value.lastIndexOf(before)) throw Error("The checked image owner changed: " + path);
  outputs.set(path, value.slice(0, position) + after + value.slice(position + before.length));
}
for (const [path, original] of originals) if (readFileSync(path, "utf8") !== original) throw Error("Concurrent image owner change");
for (const [path, output] of outputs) writeFileSync(path, output);
console.log("Applied the owned image handoff to both callers with a native allocation-identity regression");
