# XML Retained Equality

`XmlAttr` and recursive `XmlNode` now derive the framework typed retained equality owner. The derive compares each native field in order, distinguishes enum variants, and gives dynamic strings and vectors their retained child cursors; it does not use a whole-node inline comparison. This matches the existing `PartialEq` shape, including ordered attributes, text versus CDATA, and processing instruction data. It enables callers to make a paid equality decision; it does not itself wire that decision into SetCell.

The framework's existing actual equality tests derive the same owner for recursive `Node::Sequence(Vec<Node>)`, record fields, and boxed variants. The sequence cursor stores each child cursor in separately funded owned storage, and the original action retains and verifies source identity, Work, and recovery. The XML document package already reached this equality crate transitively through the value facade; a direct internal dependency and explicit derive path are necessary because that facade does not expose the equality module. The XML snapshot facade now reexports the equality module for clients. XML and XLSX lockfiles record the direct edge.

`audit-xml-retained-equality-trait.py` is a static audit of the actual XML derives, framework recursive sequence and original-action code, and dependency edges. `audit-xml-retained-equality-expat.py` independently checks all eight schema-defined XML examples with Expat 2.6.3. Neither executes a paid comparison of `XmlNode`; actual derive compilation and runtime equality await a native verification gate.

After the change, `repo limits` reports the XML schema host at 32/32 source files and 257,198/262,144 source bytes; it is near the physical limit.
