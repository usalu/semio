"""🔎 Independently inspect downloaded BIM House BCF and PDF exports."""

import argparse
import json
import zipfile
from pathlib import Path

from lxml import etree
from pypdf import PdfReader


def inspect_bcf(path):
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
        return topics


def inspect_pdf(path):
    reader = PdfReader(str(path), strict=True)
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
