// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// 🚧️schema_blockers carries the schema types of the blocker domain, the twin of `🏗️repo-schema/🚧️blocker-schemas/🦀️.rs`.

// #endregion 🧲️Header

package graphql

import "strings"

// #region 🚧️Schema Blockers

/** 🔢️ Declares one blocker enum whose members are the upper-cased wire spellings. */
func blockerEnum(name string, wires ...string) NamedType {
	values := make([][2]string, 0, len(wires))
	for _, wire := range wires {
		values = append(values, [2]string{strings.ToUpper(wire), wire})
	}
	return enumType(name, values...)
}

/** 🔢️ The closed sets of the blocker domain. */
func schemaBlockerEnums() []NamedType {
	return []NamedType{
		blockerEnum("BlockerStatus", "open", "accepted", "deferred", "duplicate", "rejected", "resolved"),
		blockerEnum("BlockerCategory", "build", "test", "tooling", "dependency", "replica", "capacity", "network", "permission", "documentation", "instruction", "flaky", "performance", "design", "other"),
		blockerEnum("BlockerSeverity", "blocking", "degrading", "friction"),
		blockerEnum("BlockerSuggestionKind", "fix", "feature", "refactor", "configuration", "documentation", "process"),
		blockerEnum("BlockerSuggestionScope", "local", "fleet"),
		blockerEnum("BlockerDecision", "accepted", "rejected", "duplicate", "deferred"),
		blockerEnum("BlockerPriority", "p0", "p1", "p2", "p3"),
	}
}

/** 🚧️ The blocker, its suggestion, a warning and the outcome of a report. */
func schemaBlocker() []NamedType {
	return []NamedType{
		&ObjectType{Name: "BlockerSuggestion", Fields: []Field{
			NewField("summary", NN(Ty("String"))), NewField("kind", NN(Ty("BlockerSuggestionKind"))), NewField("scope", NN(Ty("BlockerSuggestionScope"))),
		}},
		&ObjectType{Name: "Blocker", Fields: []Field{
			NewField("id", NN(Ty("ID"))), NewField("status", NN(Ty("BlockerStatus"))), NewField("summary", NN(Ty("String"))),
			NewField("detail", Ty("String")), NewField("category", NN(Ty("BlockerCategory"))), NewField("severity", NN(Ty("BlockerSeverity"))),
			NewField("area", Ty("String")), NewField("suggestion", NN(Ty("BlockerSuggestion"))), NewField("evidence", NNList(Ty("String"))),
			NewField("ticket", Ty("String")), NewField("goal", Ty("String")), NewField("fingerprint", NN(Ty("String"))),
			NewField("reporters", NNList(Ty("String"))), NewField("origins", NNList(Ty("String"))), NewField("confirmations", NN(Ty("Int"))),
			NewField("firstAt", NN(Ty("Long"))), NewField("lastAt", NN(Ty("Long"))), NewField("decision", Ty("BlockerDecision")),
			NewField("priority", Ty("BlockerPriority")), NewField("duplicateOf", Ty("String")), NewField("triageTicket", Ty("String")),
			NewField("resolution", Ty("String")), NewField("score", NN(Ty("Float"))),
		}},
		&ObjectType{Name: "BlockerWarning", Fields: []Field{
			NewField("origin", NN(Ty("String"))), NewField("sequence", NN(Ty("Long"))), NewField("kind", NN(Ty("String"))),
			NewField("key", NN(Ty("String"))), NewField("message", NN(Ty("String"))),
		}},
		&ObjectType{Name: "BlockerReport", Fields: []Field{
			NewField("blocker", NN(Ty("Blocker"))), NewField("confirmedExisting", NN(Ty("Boolean"))), NewField("similar", NNList(Ty("Blocker"))),
		}},
	}
}

/** 📥️ The blocker input objects. */
func schemaBlockerInputs() []NamedType {
	agent := []InputField{inputField("agent", Ty("String")), inputField("client", Ty("String")), inputField("llm", Ty("String"))}
	with := func(name string, fields ...InputField) NamedType {
		return inputType(name, append(fields, agent...)...)
	}
	return []NamedType{
		inputType("BlockerSuggestionInput", inputField("summary", NN(Ty("String"))), inputField("kind", NN(Ty("BlockerSuggestionKind"))), inputField("scope", NN(Ty("BlockerSuggestionScope")))),
		with("BlockerReportInput",
			inputField("summary", NN(Ty("String"))), inputField("detail", Ty("String")), inputField("category", NN(Ty("BlockerCategory"))),
			inputField("severity", NN(Ty("BlockerSeverity"))), inputField("area", Ty("String")), inputField("suggestion", NN(Ty("BlockerSuggestionInput"))),
			inputField("evidence", Lst(NN(Ty("String")))), inputField("ticket", Ty("String")), inputField("goal", Ty("String"))),
		with("BlockerConfirmInput", inputField("id", NN(Ty("String"))), inputField("note", Ty("String")), inputField("ticket", Ty("String"))),
		with("BlockerTriageInput",
			inputField("id", NN(Ty("String"))), inputField("decision", NN(Ty("BlockerDecision"))), inputField("priority", Ty("BlockerPriority")),
			inputField("duplicateOf", Ty("String")), inputField("ticket", Ty("String")), inputField("note", Ty("String"))),
		with("BlockerResolveInput", inputField("id", NN(Ty("String"))), inputField("resolution", NN(Ty("String"))), inputField("ticket", Ty("String"))),
	}
}

// #endregion 🚧️Schema Blockers
