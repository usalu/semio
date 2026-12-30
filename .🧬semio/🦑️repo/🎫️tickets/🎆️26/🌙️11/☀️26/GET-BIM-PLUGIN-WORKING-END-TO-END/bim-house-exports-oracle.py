"""🔎 Independently inspect downloaded BIM House BCF and PDF exports."""

import argparse
import json
import xml.etree.ElementTree as etree
import zipfile
from collections import Counter
from pathlib import Path


def validate_ifc_viewpoints(archive, model):
    """🔗 Require each selected or isolated BCF GUID to identify one IFC root."""
    roots = Counter(root.GlobalId for root in model.by_type("IfcRoot") if root.GlobalId)
    references = set()
    for name in archive.namelist():
        if name.endswith(".bcfv"):
            xml = etree.fromstring(archive.read(name))
            for section in xml.iter():
                if section.tag.rsplit("}", 1)[-1] in ("Selection", "Exceptions"):
                    references.update(node.get("IfcGuid") for node in section.iter() if "IfcGuid" in node.attrib)
    if not references:
        raise ValueError("BCF has no selected or isolated IFC components")
    for guid in sorted(references):
        if roots[guid] != 1:
            raise ValueError(f"BCF GUID {guid} occurs {roots[guid]} times in IFC")


def inspect_bcf(path, *, ifc_model=None):
    """🗂️ Parse House BCF topics and optionally validate their IFC component references."""
    with zipfile.ZipFile(path) as archive:
        if archive.testzip() is not None:
            raise ValueError("BCF archive CRC mismatch")
        version = etree.fromstring(archive.read("bcf.version"))
        if version.get("VersionId") != "2.1":
            raise ValueError("BCF version is not 2.1")
        topics = []
        for name in archive.namelist():
            if name.endswith("/markup.bcf"):
                root = etree.fromstring(archive.read(name))
                topic = root.find("Topic")
                if root.tag != "Markup" or topic is None or topic.get("Guid") != name.split("/")[0]:
                    raise ValueError("BCF topic identity mismatch")
                topics.append(topic.findtext("Title"))
        if not topics:
            raise ValueError("BCF has no topics")
        if ifc_model is not None:
            validate_ifc_viewpoints(archive, ifc_model)
        return topics


def inspect_pdf(path):
    """📐 Parse PDF page dimensions with the independent strict reader."""
    from pypdf import PdfReader

    reader = PdfReader(path, strict=True)
    pages = [(float(page.mediabox.width), float(page.mediabox.height)) for page in reader.pages]
    if not pages or any(width <= 0 or height <= 0 for width, height in pages):
        raise ValueError("PDF has no valid pages")
    return pages


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("bcf", type=Path)
    parser.add_argument("pdf", type=Path)
    args = parser.parse_args()
    topics = inspect_bcf(args.bcf)
    pages = inspect_pdf(args.pdf)
    if "Check the headroom above the main stair" not in topics:
        raise ValueError("House stair issue missing")
    if len(pages) != 3:
        raise ValueError("House sheet set must contain three pages")
    print(json.dumps({"topics": topics, "pagePoints": pages}))


if __name__ == "__main__":
    main()
