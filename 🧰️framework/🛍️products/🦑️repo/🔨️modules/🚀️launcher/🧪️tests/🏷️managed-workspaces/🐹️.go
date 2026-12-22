package launcher

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
	"testing"
)

func TestWorkspaceManaged(t *testing.T) {
	var rows []struct {
		ID, Mutation, Outcome string
		Accepted              bool
	}
	readFixture(t, workspaceLinksBase+"🧫️fixtures/🏷️managed.json", &rows)
	for _, row := range rows {
		t.Run(row.ID, func(t *testing.T) {
			root, policy := launcherSandbox(t), workspaceLinksPolicy(t)
			contract, err := readWorkspaceManagedContract(root, policy)
			if err != nil {
				t.Fatal(err)
			}
			workspaceLinksFixture(t, root, "p/one", "@example/one")
			if err := os.WriteFile(filepath.Join(root, "package.json"), []byte(`{"workspaces":["p/one"]}`), 0o644); err != nil {
				t.Fatal(err)
			}
			linked := row.Mutation == "neutral-linked" || row.Mutation == "neutral-linked-wrong"
			storeRoot, physical := filepath.Dir(contract.generationRoot), filepath.Dir(contract.generationRoot)
			if linked {
				physical = filepath.Join(root, "physical-store")
				if err := os.MkdirAll(physical, 0o755); err != nil {
					t.Fatal(err)
				}
				if err := os.MkdirAll(filepath.Dir(storeRoot), 0o755); err != nil {
					t.Fatal(err)
				}
				if err := createWorkspaceDirectoryLink(physical, storeRoot); err != nil {
					t.Fatal(err)
				}
				if physical, err = filepath.EvalSymlinks(physical); err != nil {
					t.Fatal(err)
				}
			}
			generation := strings.Repeat("a", 64)
			generationRoot := filepath.Join(contract.generationRoot, generation[:contract.prefixUnits])
			if row.Mutation == "path" {
				generationRoot = filepath.Join(root, "foreign", generation[:contract.prefixUnits])
			}
			target := filepath.Join(generationRoot, contract.rootEndpoint)
			provider := filepath.Join(generationRoot, "provider")
			if err := os.MkdirAll(filepath.Join(target, "@example"), 0o755); err != nil {
				t.Fatal(err)
			}
			if err := os.Mkdir(provider, 0o755); err != nil {
				t.Fatal(err)
			}
			if err := createWorkspaceDirectoryLink(provider, filepath.Join(target, "@example/one")); err != nil {
				t.Fatal(err)
			}
			endpoint := filepath.Join(root, policy.Directory)
			if err := createWorkspaceDirectoryLink(target, endpoint); err != nil {
				t.Fatal(err)
			}
			binding := map[string]any{"sourceDirectory": endpoint, "targetDirectory": target}
			ready := map[string]any{"version": contract.readyVersion, "purpose": contract.readyPurpose, "scope": contract.rootScope, "generation": generation, "ownerRelationSha256": strings.Repeat("b", 64), "groupSha256": strings.Repeat("c", 64), "recipeSha256": strings.Repeat("d", 64), "members": []any{}, "bindings": []any{binding}, "ownerReferences": []any{}, "singletons": []any{}}
			switch row.Mutation {
			case "neutral", "neutral-wrong", "neutral-target", "neutral-duplicate":
				neutral := filepath.Join(filepath.Dir(contract.generationRoot), "consumer", "neutral")
				if row.Mutation == "neutral-wrong" {
					neutral = filepath.Join(filepath.Dir(contract.generationRoot), "foreign", "neutral")
				}
				binding["sourceDirectory"] = filepath.Join(neutral, policy.Directory)
				if row.Mutation == "neutral-target" {
					binding["targetDirectory"] = provider
				}
				if row.Mutation == "neutral-duplicate" {
					ready["bindings"] = []any{binding, binding}
				}
			case "neutral-linked", "neutral-linked-wrong":
				base := physical
				if row.Mutation == "neutral-linked-wrong" {
					base = filepath.Join(root, "foreign-store")
				}
				relative, err := filepath.Rel(storeRoot, contract.neutralRoot)
				if err != nil {
					t.Fatal(err)
				}
				binding["sourceDirectory"] = filepath.Join(base, relative, policy.Directory)
			case "generation":
				ready["generation"] = strings.Repeat("e", 64)
			case "binding-source":
				binding["sourceDirectory"] = filepath.Join(root, "wrong")
			case "binding-target":
				binding["targetDirectory"] = provider
			case "purpose":
				ready["purpose"] = "forged"
			case "version":
				ready["version"] = 0
			case "unknown-field":
				ready["authority"] = true
			case "missing-members":
				delete(ready, "members")
			}
			bytes, _ := json.Marshal(ready)
			receipt := filepath.Join(generationRoot, contract.receiptName)
			if err := os.WriteFile(receipt, bytes, 0o644); err != nil {
				t.Fatal(err)
			}
			before, err := os.Lstat(endpoint)
			if err != nil {
				t.Fatal(err)
			}
			namespaceBefore, err := os.Stat(target)
			if err != nil {
				t.Fatal(err)
			}
			classification, err := ClassifyWorkspaceNamespace(root, policy)
			if (err == nil) != (row.Accepted || row.Outcome != "refused") {
				t.Fatalf("accepted=%v outcome=%q error=%v", row.Accepted, row.Outcome, err)
			}
			if !row.Accepted && err == nil {
				if classification.Kind != "drifted" || classification.Authority || classification.Readiness || classification.ContentObserved {
					t.Fatalf("unprovable binding was not handed over: %+v", classification)
				}
				if err := PrepareWorkspacePackageLinks(context.Background(), root, policy); err != nil {
					t.Fatal(err)
				}
			}
			if row.Accepted {
				if classification.Kind != "managed" || classification.Authority || classification.Readiness || classification.ContentObserved {
					t.Fatalf("classification attested authority: %+v", classification)
				}
				if err := PrepareWorkspacePackageLinks(context.Background(), root, policy); err != nil {
					t.Fatal(err)
				}
			}
			after, err := os.Lstat(endpoint)
			if err != nil {
				t.Fatal(err)
			}
			namespaceAfter, err := os.Stat(target)
			if err != nil {
				t.Fatal(err)
			}
			if !os.SameFile(before, after) || !before.ModTime().Equal(after.ModTime()) || !namespaceBefore.ModTime().Equal(namespaceAfter.ModTime()) {
				t.Fatal("managed namespace was mutated")
			}
			current, err := os.ReadFile(receipt)
			if err != nil || string(current) != string(bytes) {
				t.Fatalf("managed receipt was mutated: %v", err)
			}
		})
	}
}

func TestWorkspaceDetached(t *testing.T) {
	var rows []struct {
		ID, Mutation string
		Accepted     bool
	}
	readFixture(t, workspaceLinksBase+"🧫️fixtures/🔌️detached.json", &rows)
	registry := loadRegistry(t)
	for _, row := range rows {
		t.Run(row.ID, func(t *testing.T) {
			root, policy := launcherSandbox(t), workspaceLinksPolicy(t)
			contract, err := readWorkspaceManagedContract(root, policy)
			if err != nil {
				t.Fatal(err)
			}
			prefix := strings.Repeat("a", contract.prefixUnits)
			store, name := contract.generationRoot, contract.rootEndpoint
			switch row.Mutation {
			case "foreign-store", "foreign-attached":
				store = filepath.Join(root, "foreign")
			case "wrong-name":
				name = "elsewhere"
			case "wrong-generation":
				prefix = strings.Repeat("z", contract.prefixUnits)
			case "other-store-depth":
				store = filepath.Join(store, "deeper")
			}
			target := filepath.Join(store, prefix, name)
			endpoint := filepath.Join(root, policy.Directory)
			link := target
			if row.Mutation == "relative" {
				if link, err = filepath.Rel(filepath.Dir(endpoint), target); err != nil {
					t.Fatal(err)
				}
			}
			if row.Mutation == "unready-image" || row.Mutation == "foreign-attached" {
				if err := os.MkdirAll(target, 0o755); err != nil {
					t.Fatal(err)
				}
			}
			if err := createWorkspaceDirectoryLink(link, endpoint); err != nil {
				t.Fatal(err)
			}
			if _, err := os.Stat(endpoint); row.Mutation != "unready-image" && row.Mutation != "foreign-attached" && !os.IsNotExist(err) {
				t.Fatalf("store is attached: %v", err)
			}
			classification, err := ClassifyWorkspaceNamespace(root, policy)
			if (err == nil) != row.Accepted {
				t.Fatalf("accepted=%v error=%v", row.Accepted, err)
			}
			if row.Accepted {
				if classification.Kind != "detached" || classification.Authority || classification.Readiness || classification.ContentObserved {
					t.Fatalf("classification attested authority: %+v", classification)
				}
				if err := PrepareWorkspacePackageLinks(context.Background(), root, policy); err != nil {
					t.Fatal(err)
				}
			} else {
				var failure Failure
				if !asFailure(err, &failure) || failure.ID != "namespaceDangling" {
					t.Fatalf("refusal without remedy: %v", err)
				}
				for _, language := range registry.Languages {
					text := registry.Say(language, failure.ID, failure.Values)
					if !strings.Contains(text, endpoint) || !strings.Contains(text, "repo dependencies sync --all") || strings.Contains(text, "{") {
						t.Fatalf("%s refusal does not name the remedy: %s", language, text)
					}
				}
				if err := PrepareWorkspacePackageLinks(context.Background(), root, policy); err == nil {
					t.Fatal("foreign dangling namespace accepted")
				}
			}
			kept, err := os.Readlink(endpoint)
			if err != nil || kept != link {
				t.Fatalf("dangling link was mutated: %q %v", kept, err)
			}
		})
	}
}

// 🏘️foreignStateNamespace links the checkout to a generation published under another machine state of the declared store layout.
func foreignStateNamespace(t *testing.T, root string, policy WorkspaceLinksPolicy, mutation string) (endpoint, state, declared, target string) {
	t.Helper()
	contract, err := readWorkspaceManagedContract(root, policy)
	if err != nil {
		t.Fatal(err)
	}
	declared = MachinePath(os.Getenv, root, ".cache")
	layout, err := filepath.Rel(declared, contract.generationRoot)
	if err != nil {
		t.Fatal(err)
	}
	if state, err = filepath.EvalSymlinks(shortStateDirectory(t)); err != nil {
		t.Fatal(err)
	}
	store := filepath.Join(state, layout)
	if mutation == "layout" {
		store = filepath.Join(state, "elsewhere")
	}
	if mutation != "store-absent" {
		if err := os.MkdirAll(contract.generationRoot, 0o755); err != nil {
			t.Fatal(err)
		}
	}
	generation := strings.Repeat("a", 64)
	target = filepath.Join(store, generation[:contract.prefixUnits], contract.rootEndpoint)
	if err := os.MkdirAll(target, 0o755); err != nil {
		t.Fatal(err)
	}
	endpoint = filepath.Join(root, policy.Directory)
	consumers := filepath.Join(filepath.Dir(store), "consumer")
	binding := map[string]any{"sourceDirectory": endpoint, "targetDirectory": target}
	claim := ""
	switch mutation {
	case "neutral", "neutral-unclaimed", "neutral-foreign-claim":
		binding["sourceDirectory"] = filepath.Join(consumers, "neutral", policy.Directory)
		if mutation == "neutral" {
			claim = root
		} else if mutation == "neutral-foreign-claim" {
			claim = filepath.Join(root, "other")
		}
	case "foreign-binding":
		binding["sourceDirectory"] = filepath.Join(root, "other", policy.Directory)
	case "generation":
		generation = strings.Repeat("e", 64)
	}
	if claim != "" {
		if err := os.MkdirAll(consumers, 0o755); err != nil {
			t.Fatal(err)
		}
		digest := sha256.Sum256([]byte(root))
		record, _ := json.Marshal(map[string]any{"version": 1, "purpose": "dependency-consumer", "root": claim, "atMs": 0, "rows": []any{}})
		if err := os.WriteFile(filepath.Join(consumers, hex.EncodeToString(digest[:])[:20]+".consumer.json"), record, 0o644); err != nil {
			t.Fatal(err)
		}
	}
	ready := map[string]any{"version": contract.readyVersion, "purpose": contract.readyPurpose, "scope": contract.rootScope, "generation": generation, "ownerRelationSha256": strings.Repeat("b", 64), "groupSha256": strings.Repeat("c", 64), "recipeSha256": strings.Repeat("d", 64), "members": []any{}, "bindings": []any{binding}, "ownerReferences": []any{}, "singletons": []any{}}
	if mutation == "unknown-field" {
		ready["authority"] = true
	}
	if mutation != "missing-receipt" {
		bytes, _ := json.Marshal(ready)
		if err := os.WriteFile(filepath.Join(filepath.Dir(target), contract.receiptName), bytes, 0o644); err != nil {
			t.Fatal(err)
		}
	}
	if err := createWorkspaceDirectoryLink(target, endpoint); err != nil {
		t.Fatal(err)
	}
	return endpoint, state, declared, target
}

func TestWorkspaceForeignState(t *testing.T) {
	var rows []struct {
		ID, Mutation string
		Accepted     bool
	}
	readFixture(t, workspaceLinksBase+"🧫️fixtures/🏘️foreign-state.json", &rows)
	registry := loadRegistry(t)
	for _, row := range rows {
		t.Run(row.ID, func(t *testing.T) {
			root, policy := launcherSandbox(t), workspaceLinksPolicy(t)
			endpoint, state, declared, target := foreignStateNamespace(t, root, policy, row.Mutation)
			_, err := ClassifyWorkspaceNamespace(root, policy)
			if err == nil {
				t.Fatal("a namespace of another store was admitted")
			}
			var failure Failure
			if recognized := asFailure(err, &failure) && failure.ID == "namespaceForeignState"; recognized != row.Accepted {
				t.Fatalf("recognized=%v error=%v", recognized, err)
			}
			if row.Accepted {
				for _, language := range registry.Languages {
					text := registry.Say(language, failure.ID, failure.Values)
					for _, part := range []string{endpoint, target, declared, "SEMIO_MACHINE_STATE_DIRECTORY=" + state, "repo dependencies sync --all"} {
						if !strings.Contains(text, part) {
							t.Fatalf("%s refusal does not name %s: %s", language, part, text)
						}
					}
					if strings.Contains(text, "{") {
						t.Fatalf("%s refusal keeps a placeholder: %s", language, text)
					}
				}
			}
			if err := PrepareWorkspacePackageLinks(context.Background(), root, policy); err == nil {
				t.Fatal("a namespace of another store was prepared")
			}
			if kept, err := os.Readlink(endpoint); err != nil || kept != target {
				t.Fatalf("namespace link was mutated: %q %v", kept, err)
			}
		})
	}
}

// 🔁️A namespace of another machine state of the same checkout never blocks its repair, and every other operation is refused naming the state to declare.
func TestWorkspaceForeignStateNeverBlocksItsRepair(t *testing.T) {
	policy := workspaceLinksPolicy(t)
	for _, language := range []string{"en", "de"} {
		for _, row := range []struct {
			args    []string
			blocked bool
		}{{[]string{"dependencies", "sync", "--all"}, false}, {[]string{"run", "a:b"}, true}} {
			setup, sandbox := seededHost(t, map[string]string{"SEMIO_LANGUAGE": language}, true), launcherSandbox(t)
			_, state, _, _ := foreignStateNamespace(t, sandbox, policy, "none")
			setup.host.Prepare = func(ctx context.Context, _ string) error { return PrepareWorkspacePackageLinks(ctx, sandbox, policy) }
			handedOff := false
			setup.host.HandOff = func(string, []string, []string) error { handedOff = true; return nil }
			code := setup.host.Execute(context.Background(), setup.root, "build", row.args)
			notices := strings.Join(setup.log.err, "\n")
			if handedOff == row.blocked || (code != 0) != row.blocked || !strings.Contains(notices, "SEMIO_MACHINE_STATE_DIRECTORY="+state) {
				t.Fatalf("%s %v: code=%d handedOff=%v notices=%q", language, row.args, code, handedOff, notices)
			}
		}
	}
}

func TestWorkspaceDetachedHandsOverToTheImplementation(t *testing.T) {
	setup, sandbox, policy := seededHost(t, map[string]string{"SEMIO_LANGUAGE": "en"}, true), launcherSandbox(t), workspaceLinksPolicy(t)
	contract, err := readWorkspaceManagedContract(sandbox, policy)
	if err != nil {
		t.Fatal(err)
	}
	if err := createWorkspaceDirectoryLink(filepath.Join(contract.generationRoot, strings.Repeat("b", contract.prefixUnits), contract.rootEndpoint), filepath.Join(sandbox, policy.Directory)); err != nil {
		t.Fatal(err)
	}
	setup.host.Prepare = func(ctx context.Context, _ string) error { return PrepareWorkspacePackageLinks(ctx, sandbox, policy) }
	handedOff := false
	setup.host.HandOff = func(string, []string, []string) error { handedOff = true; return nil }
	if code := setup.host.Execute(context.Background(), setup.root, "build", []string{"--help"}); code != 0 || !handedOff {
		t.Fatalf("detached store blocked the implementation: code=%d notices=%q", code, setup.log.err)
	}
}

func TestWorkspaceDriftedHandsOverToTheImplementation(t *testing.T) {
	setup, sandbox, policy := seededHost(t, map[string]string{"SEMIO_LANGUAGE": "en"}, true), launcherSandbox(t), workspaceLinksPolicy(t)
	contract, err := readWorkspaceManagedContract(sandbox, policy)
	if err != nil {
		t.Fatal(err)
	}
	generation := filepath.Join(contract.generationRoot, strings.Repeat("b", contract.prefixUnits))
	target := filepath.Join(generation, contract.rootEndpoint)
	if err := os.MkdirAll(target, 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(generation, contract.receiptName), []byte(`{"version":9999,"bindings":[{"unforeseen":true}]}`), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := createWorkspaceDirectoryLink(target, filepath.Join(sandbox, policy.Directory)); err != nil {
		t.Fatal(err)
	}
	setup.host.Prepare = func(ctx context.Context, _ string) error { return PrepareWorkspacePackageLinks(ctx, sandbox, policy) }
	handedOff := false
	setup.host.HandOff = func(string, []string, []string) error { handedOff = true; return nil }
	if code := setup.host.Execute(context.Background(), setup.root, "build", []string{"--help"}); code != 0 || !handedOff {
		t.Fatalf("a receipt of a future format blocked the implementation: code=%d notices=%q", code, setup.log.err)
	}
}

// 🩹️The repair operations the catalogue declares without dependencies run when the namespace link is unusable and name the remedy; an operation that needs dependencies is refused with the same remedy in every language.
func TestUnusableNamespaceNeverBlocksItsRepair(t *testing.T) {
	policy := workspaceLinksPolicy(t)
	for _, language := range []string{"en", "de"} {
		for _, row := range []struct {
			args    []string
			blocked bool
		}{{[]string{"dependencies", "sync", "--all"}, false}, {[]string{"--language", language, "tools", "setup", "toolchains"}, false}, {[]string{"capacity", "status"}, false}, {[]string{"run", "a:b"}, true}} {
			setup, sandbox := seededHost(t, map[string]string{"SEMIO_LANGUAGE": language}, true), launcherSandbox(t)
			contract, err := readWorkspaceManagedContract(sandbox, policy)
			if err != nil {
				t.Fatal(err)
			}
			target := filepath.Join(contract.generationRoot, strings.Repeat("c", contract.prefixUnits+1), contract.rootEndpoint)
			if err := os.MkdirAll(target, 0o755); err != nil {
				t.Fatal(err)
			}
			if err := createWorkspaceDirectoryLink(target, filepath.Join(sandbox, policy.Directory)); err != nil {
				t.Fatal(err)
			}
			setup.host.Prepare = func(ctx context.Context, _ string) error { return PrepareWorkspacePackageLinks(ctx, sandbox, policy) }
			handedOff := false
			setup.host.HandOff = func(string, []string, []string) error { handedOff = true; return nil }
			code := setup.host.Execute(context.Background(), setup.root, "build", row.args)
			notice := lines(setup.log.err)
			if row.blocked == handedOff || (code != 0) != row.blocked || !strings.Contains(notice, RepairCommand) || strings.Contains(notice, "{") || strings.Contains(notice, "Unexpected error") || strings.Contains(notice, "Unerwarteter Fehler") {
				t.Fatalf("%v (%s): code=%d handedOff=%v notice=%q", row.args, language, code, handedOff, notice)
			}
		}
	}
}

const selfContainedVectors = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🥾️fleet-entry/🧫️fixtures/🔣️.json"

type selfContainedRow struct {
	ID, Platform, Namespace, Script, Outcome string
	Environment, Links                       map[string]string
	Files                                    []string
}

// 📏️linkedOutsideBytes is the length of the namespace link target observed on the worker whose boot program was refused.
const linkedOutsideBytes = 89

// 🧭️outsideNamespace links the checkout to an attached directory beside it, outside the declared generation store.
func outsideNamespace(t *testing.T, box, checkout string, policy WorkspaceLinksPolicy) {
	t.Helper()
	contract, err := readWorkspaceManagedContract(checkout, policy)
	if err != nil {
		t.Fatal(err)
	}
	sibling := strings.Repeat("s", linkedOutsideBytes-len("../")-len("/node_modules"))
	link, target := "../"+sibling+"/node_modules", filepath.Join(box, sibling, "node_modules")
	if len(link) != linkedOutsideBytes {
		t.Fatalf("link of %d bytes", len(link))
	}
	if runtime.GOOS == "windows" {
		link = target
	}
	for _, directory := range []string{target, contract.generationRoot} {
		if err := os.MkdirAll(directory, 0o755); err != nil {
			t.Fatal(err)
		}
	}
	if err := createWorkspaceDirectoryLink(link, filepath.Join(checkout, policy.Directory)); err != nil {
		t.Fatal(err)
	}
}

// 🔮️selfContainedOracle asks the independent oracle for the outcome of every vector.
func selfContainedOracle(t *testing.T) map[string]string {
	t.Helper()
	python, err := exec.LookPath("python3")
	if err != nil {
		if python, err = exec.LookPath("python"); err != nil {
			t.Skip("no Python for the independent oracle")
		}
	}
	root := testRoot(t)
	script := filepath.Join(root, filepath.FromSlash("🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🧪️tests/🏷️managed-workspaces/🐍️.py"))
	output, err := exec.Command(python, "-I", script, filepath.Join(root, filepath.FromSlash(selfContainedVectors))).Output()
	if err != nil {
		t.Fatal(err)
	}
	outcomes := map[string]string{}
	if err := json.Unmarshal(output, &outcomes); err != nil {
		t.Fatal(err)
	}
	return outcomes
}

func TestSelfContainedOracleAgreesWithTheVectors(t *testing.T) {
	var rows []selfContainedRow
	readFixture(t, selfContainedVectors, &rows)
	outcomes := selfContainedOracle(t)
	if len(outcomes) != len(rows) {
		t.Fatalf("oracle judged %d of %d vectors", len(outcomes), len(rows))
	}
	for _, row := range rows {
		if outcomes[row.ID] != row.Outcome {
			t.Fatalf("%s: oracle %q, vector %q", row.ID, outcomes[row.ID], row.Outcome)
		}
	}
}

// 🥾️A script lying directly in the fleet entry directory runs although the namespace link is unusable; every other script and a foreign or dangling namespace are refused as before.
func TestUnusableNamespaceNeverBlocksTheBootProgram(t *testing.T) {
	var rows []selfContainedRow
	readFixture(t, selfContainedVectors, &rows)
	policy, registry := workspaceLinksPolicy(t), loadRegistry(t)
	declared, err := LoadFleetEntry(testRoot(t), registry.Languages)
	if err != nil {
		t.Fatal(err)
	}
	for _, language := range registry.Languages {
		for _, row := range rows {
			t.Run(language+"/"+row.ID, func(t *testing.T) {
				box := launcherSandbox(t)
				environment := map[string]string{"SEMIO_LANGUAGE": language}
				setup := seededHost(t, environment, true)
				t.Setenv(machineStateEnvironment, shortStateDirectory(t))
				checkout := filepath.Join(box, "checkout")
				if err := os.MkdirAll(checkout, 0o755); err != nil {
					t.Fatal(err)
				}
				place := func(text string) string { return filepath.FromSlash(strings.ReplaceAll(text, "{box}", box)) }
				for _, file := range row.Files {
					if err := os.MkdirAll(filepath.Dir(place(file)), 0o755); err != nil {
						t.Fatal(err)
					}
					if err := os.WriteFile(place(file), []byte("export {};\n"), 0o644); err != nil {
						t.Fatal(err)
					}
				}
				for link, target := range row.Links {
					if filepath.Ext(target) == "" {
						if err := os.MkdirAll(place(target), 0o755); err != nil {
							t.Fatal(err)
						}
					}
					if err := os.MkdirAll(filepath.Dir(place(link)), 0o755); err != nil {
						t.Fatal(err)
					}
					if err := os.Symlink(place(target), place(link)); err != nil {
						t.Skipf("no symbolic links: %v", err)
					}
				}
				switch row.Namespace {
				case "outside":
					outsideNamespace(t, box, checkout, policy)
				case "foreign":
					foreignStateNamespace(t, checkout, policy, "none")
				case "dangling":
					contract, err := readWorkspaceManagedContract(checkout, policy)
					if err != nil {
						t.Fatal(err)
					}
					if err := os.MkdirAll(contract.generationRoot, 0o755); err != nil {
						t.Fatal(err)
					}
					if err := createWorkspaceDirectoryLink(filepath.Join(box, "gone", "node_modules"), filepath.Join(checkout, policy.Directory)); err != nil {
						t.Fatal(err)
					}
				}
				if err := os.WriteFile(filepath.Join(checkout, "package.json"), []byte(`{"workspaces":[]}`), 0o644); err != nil {
					t.Fatal(err)
				}
				for name, value := range row.Environment {
					environment[name] = place(value)
				}
				setup.host.Target = func() (string, string, bool) { return row.Platform, "x64", false }
				setup.host.Provide = func(request ProvisionRequest) ProvisionRequest {
					request.Platform = "linux"
					return request
				}
				setup.host.Prepare = func(ctx context.Context, _ string) error { return PrepareWorkspacePackageLinks(ctx, checkout, policy) }
				handedOff := false
				setup.host.HandOff = func(string, []string, []string) error { handedOff = true; return nil }
				code := setup.host.Execute(context.Background(), setup.root, "script", []string{place(row.Script)})
				notice := lines(setup.log.err)
				allowed := row.Outcome == "handedOff"
				if handedOff != allowed || (code == 0) != allowed || strings.Contains(notice, "{") {
					t.Fatalf("code=%d handedOff=%v notice=%q", code, handedOff, notice)
				}
				var expected []string
				switch {
				case allowed && row.Namespace == "outside":
					expected = []string{declared.Name[language], RepairCommand}
				case row.Outcome == "namespaceUnusable":
					expected = []string{strings.SplitN(registry.Messages[row.Outcome][language], "{", 2)[0], RepairCommand}
				case row.Outcome == "namespaceForeignState":
					expected = []string{"SEMIO_MACHINE_STATE_DIRECTORY=", RepairCommand}
				case row.Outcome == "namespaceDangling":
					expected = []string{filepath.Join(box, "gone", "node_modules"), RepairCommand}
				}
				for _, part := range expected {
					if !strings.Contains(notice, part) {
						t.Fatalf("notice does not name %q: %q", part, notice)
					}
				}
			})
		}
	}
}

// 🧨️A missing, extended or incomplete declaration is an error, so that the namespace gate stays closed.
func TestDoubtfulFleetEntryDeclarationIsRefused(t *testing.T) {
	languages := loadRegistry(t).Languages
	raw, err := os.ReadFile(filepath.Join(testRoot(t), filepath.FromSlash(FleetEntryPath)))
	if err != nil {
		t.Fatal(err)
	}
	for name, change := range map[string]func(map[string]any){
		"unknown field":    func(d map[string]any) { d["extra"] = 1 },
		"later version":    func(d map[string]any) { d["version"] = 2 },
		"missing language": func(d map[string]any) { delete(d["name"].(map[string]any), "de") },
		"missing platform": func(d map[string]any) { delete(d["directories"].(map[string]any), "linux") },
		"parent step": func(d map[string]any) {
			d["directories"].(map[string]any)["linux"].(map[string]any)["path"] = []any{".."}
		},
	} {
		document := map[string]any{}
		if err := json.Unmarshal(raw, &document); err != nil {
			t.Fatal(err)
		}
		change(document)
		changed, _ := json.Marshal(document)
		root := launcherSandbox(t)
		path := filepath.Join(root, filepath.FromSlash(FleetEntryPath))
		if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(path, changed, 0o644); err != nil {
			t.Fatal(err)
		}
		if _, err := LoadFleetEntry(root, languages); err == nil {
			t.Fatalf("%s accepted", name)
		}
	}
	if _, err := LoadFleetEntry(launcherSandbox(t), languages); err == nil {
		t.Fatal("a checkout without a declaration answered one")
	}
}
