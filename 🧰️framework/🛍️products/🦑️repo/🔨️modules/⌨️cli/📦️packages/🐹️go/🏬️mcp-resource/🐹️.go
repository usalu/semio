// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// 🏬️mcp_resource carries the MCP resource handlers of the cli.

// #endregion 🧲️Header

package cli

import (
	context "context"
	json "encoding/json"
	fmt "fmt"
	os "os"
	filepath "path/filepath"
	strings "strings"

	codebasepkg "github.com/usalu/semio/repo/codebase"
	languagespkg "github.com/usalu/semio/repo/languages"
	model "github.com/usalu/semio/repo/model"
	ticketspkg "github.com/usalu/semio/repo/tickets"
	workspace "github.com/usalu/semio/repo/workspace"
)

// #region 🔌️Mcp Surface

// #region 🏬️Mcp Resources Handlers

// 🤚️MCP resource handler functions for resource listing and reading.
// 📩️handleRepoResource holds the data fields for a handleRepoResource record.
func (repository *mcpRepository) handleRepoResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	query := `query Repo { repo { id name bundles { id } tickets { id } policies { id } contributors { id } } }`
	result, err := repository.query(ctx,query, nil)
	if err != nil {
		return nil, err
	}
	yaml, err := languagespkg.JsonToYaml(result)
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "text/plain",
			Text:     yaml,
		},
	}, nil
}

// 💿️handleBundlesResource holds the data fields for a handleBundlesResource record.
func (repository *mcpRepository) handleBundlesResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	query := `query Bundles { repo { bundles { id name root sourceRoot projectType tags kind } } }`
	result, err := repository.query(ctx,query, nil)
	if err != nil {
		return nil, err
	}
	yaml, err := languagespkg.JsonToYaml(result)
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "text/plain",
			Text:     yaml,
		},
	}, nil
}

// 📦️handleBundleResource holds the data fields for a handleBundleResource record.
func (repository *mcpRepository) handleBundleResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	id := model.UriToId(request.Params.URI)
	if id == "" {
		return nil, fmt.Errorf("invalid bundle URI: %s", request.Params.URI)
	}
	// Resolve bundle name from ID by walking bundles
	bundles := repository.repo.GetBundles()
	norm := func(s string) string {
		r := strings.ReplaceAll(s, "\uFE0E", "")
		return strings.ReplaceAll(r, "\uFE0F", "")
	}
	var bundleName string
	for _, b := range bundles {
		if norm(b.GetID()) == norm(id) {
			bundleName = b.Name
			break
		}
	}
	if bundleName == "" {
		bundleName = id
	}
	query := `query Bundle($id: String!) { bundle(name: $id) { id name root sourceRoot projectType tags kind } }`
	result, err := repository.query(ctx,query, map[string]interface{}{"id": bundleName})
	if err != nil {
		return nil, err
	}
	yaml, err := languagespkg.JsonToYaml(result)
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "text/plain",
			Text:     yaml,
		},
	}, nil
}

// 🗂️ReadMcpInventory binds the closed file or folder projection to an explicit repository.
func ReadMcpInventory(ctx context.Context, root, uri string) (string, error) {
	repository, err := newMcpRepository(root)
	if err != nil {
		return "", err
	}
	return repository.inventoryResource(ctx, uri)
}

// 📄️ McpInventoryItem is the closed file or folder projection.
type McpInventoryItem struct {
	ID        string  `json:"id"`
	Path      string  `json:"path"`
	Name      string  `json:"name"`
	Kind      string  `json:"kind"`
	Extension *string `json:"extension,omitempty"`
}

// 🧭️ VisitMcpInventory reads only the needed part of the shared repository path inventory.
func VisitMcpInventory(root, directory, after string, folders bool, check func() bool, visit func(McpInventoryItem) bool) error {
	var index *model.ArtifactIndex
	return workspace.VisitConsideredPaths(root, directory, after, folders, check, func(path string) bool {
		physical, err := filepath.EvalSymlinks(filepath.Join(root, filepath.FromSlash(path)))
		if err != nil {
			return true
		}
		relative, err := filepath.Rel(root, physical)
		if err != nil || !filepath.IsLocal(relative) {
			return true
		}
		if index == nil {
			index = model.NewArtifactIndex(root, codebasepkg.InventoryBundles(root))
		}
		name := filepath.Base(path)
		if folders {
			return visit(McpInventoryItem{ID: index.BuildFolderID(path, nil), Path: path, Name: name, Kind: index.FolderKind(path).String()})
		}
		extension := filepath.Ext(path)
		return visit(McpInventoryItem{ID: index.BuildFileID(path, nil), Path: path, Name: name, Kind: model.DeriveFileKind(name), Extension: &extension})
	})
}

// 🔐️ ValidateMcpInventoryDirectory accepts only ordinary directory components beneath the physical root.
func ValidateMcpInventoryDirectory(root, directory string) bool {
	scoped := root
	for _, name := range strings.Split(directory, "/") {
		if name == "" && directory == "" {
			continue
		}
		if !filepath.IsLocal(name) || name == "." || strings.ContainsAny(name, ":\\") {
			return false
		}
		scoped = filepath.Join(scoped, name)
		info, err := os.Lstat(scoped)
		if err != nil || !info.IsDir() || info.Mode()&os.ModeSymlink != 0 {
			return false
		}
	}
	physical, err := filepath.EvalSymlinks(scoped)
	if err != nil {
		return false
	}
	relative, err := filepath.Rel(root, physical)
	return err == nil && filepath.IsLocal(relative)
}

func (repository *mcpRepository) inventoryResource(ctx context.Context, uri string) (string, error) {
	switch uri {
	case "repo://folders":
		return repository.query(ctx, `query Folders { repo { folders { id path name kind } } }`, nil)
	case "repo://files":
		return repository.query(ctx, `query Files { repo { files { id path name kind extension } } }`, nil)
	default:
		return "", fmt.Errorf("unknown inventory resource: %s", uri)
	}
}

func (repository *mcpRepository) handleFoldersResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	result, err := repository.inventoryResource(ctx, request.Params.URI)
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "application/json",
			Text:     result,
		},
	}, nil
}

func (repository *mcpRepository) handleFolderResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	id := model.UriToId(request.Params.URI)
	path := repository.artifactPath(id)
 if path == "" { return nil, fmt.Errorf("artifact is outside this repository: %s", id) }
	query := `query Folder($path: String!) { folder(path: $path) { id path name kind parent { path } children { path name kind } files { path name kind } breachs { id } } }`
	result, err := repository.query(ctx,query, map[string]interface{}{"path": path})
	if err != nil {
		return nil, err
	}
	yaml, err := languagespkg.JsonToYaml(result)
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "text/plain",
			Text:     yaml,
		},
	}, nil
}

func (repository *mcpRepository) handleFilesResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	result, err := repository.inventoryResource(ctx, request.Params.URI)
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "application/json",
			Text:     result,
		},
	}, nil
}

// 📄️handleFileResource holds the data fields for a handleFileResource record.
func (repository *mcpRepository) handleFileResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	id := model.UriToId(request.Params.URI)
	path := repository.artifactPath(id)
 if path == "" { return nil, fmt.Errorf("artifact is outside this repository: %s", id) }
	query := `query File($path: String!) { file(path: $path) { id path name kind extension folder { path } bundle { name } breachs { id } } }`
	result, err := repository.query(ctx,query, map[string]interface{}{"path": path})
	if err != nil {
		return nil, err
	}
	yaml, err := languagespkg.JsonToYaml(result)
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "text/plain",
			Text:     yaml,
		},
	}, nil
}

func (repository *mcpRepository) handleSectionsResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	id := model.UriToId(request.Params.URI)
	path := repository.artifactPath(id)
 if path == "" { return nil, fmt.Errorf("artifact is outside this repository: %s", id) }
	query := `query Sections($path: String!) { file(path: $path) { sections { id path name range { start end } definitions { name } children { name } } } }`
	result, err := repository.query(ctx,query, map[string]interface{}{"path": path})
	if err != nil {
		return nil, err
	}
	yaml, err := languagespkg.JsonToYaml(result)
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "text/plain",
			Text:     yaml,
		},
	}, nil
}

// 📑️handleSectionResource holds the data fields for a handleSectionResource record.
func (repository *mcpRepository) handleSectionResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	id := model.UriToId(request.Params.URI)
	if id == "" {
		return nil, fmt.Errorf("invalid section URI: %s", request.Params.URI)
	}
	path := repository.artifactPath(id)
 if path == "" { return nil, fmt.Errorf("artifact is outside this repository: %s", id) }
	sectionSlugs := model.IdToSectionPath(id)
	if len(sectionSlugs) == 0 {
		return nil, fmt.Errorf("invalid section URI: %s", request.Params.URI)
	}
	sectionPath := make([]string, len(sectionSlugs))
	for i, s := range sectionSlugs {
		sectionPath[i] = workspace.TitleizeSlug(s)
	}

	query := `query Section($path: String!, $sectionPath: [String!]!) { section(path: $path, sectionPath: $sectionPath) { id path name range { start end } } }`
	result, err := repository.query(ctx,query, map[string]interface{}{"path": path, "sectionPath": sectionPath})
	if err != nil {
		return nil, err
	}
	yaml, err := languagespkg.JsonToYaml(result)
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "text/plain",
			Text:     yaml,
		},
	}, nil
}

// 📖️handleDefinitionsResource holds the data fields for a handleDefinitionsResource record.
func (repository *mcpRepository) handleDefinitionsResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	id := model.UriToId(request.Params.URI)
	path := repository.artifactPath(id)
 if path == "" { return nil, fmt.Errorf("artifact is outside this repository: %s", id) }
	query := `query Definitions($path: String!) { file(path: $path) { definitions { id name kind range { start end } } } }`
	result, err := repository.query(ctx,query, map[string]interface{}{"path": path})
	if err != nil {
		return nil, err
	}
	yaml, err := languagespkg.JsonToYaml(result)
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "text/plain",
			Text:     yaml,
		},
	}, nil
}

// 🔷️handleDefinitionResource holds the data fields for a handleDefinitionResource record.
func (repository *mcpRepository) handleDefinitionResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	id := model.UriToId(request.Params.URI)
	if id == "" {
		return nil, fmt.Errorf("invalid definition URI: %s", request.Params.URI)
	}
	path := repository.artifactPath(id)
 if path == "" { return nil, fmt.Errorf("artifact is outside this repository: %s", id) }
	defName := model.IdToDefinitionName(id)
	if defName == "" {
		return nil, fmt.Errorf("invalid definition URI: %s", request.Params.URI)
	}
	name := workspace.TitleizeSlug(defName)

	query := `query Definition($path: String!, $name: String!) { definition(path: $path, name: $name) { id name kind range { start end } } }`
	result, err := repository.query(ctx,query, map[string]interface{}{"path": path, "name": name})
	if err != nil {
		return nil, err
	}
	yaml, err := languagespkg.JsonToYaml(result)
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "text/plain",
			Text:     yaml,
		},
	}, nil
}

// 🎫️handleTicketsResource holds the data fields for a handleTicketsResource record.
func (repository *mcpRepository) ticketListing(ctx context.Context) (string, error) {
 result, err := repository.query(ctx, `query Tickets { repo { tickets { id slug title status prompt interactions { prompt } } } }`, nil); if err != nil { return "", err }; return languagespkg.JsonToYaml(result)
}

func (repository *mcpRepository) handleTicketsResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
 text, err := repository.ticketListing(ctx); if err != nil { return nil, err }; page, next, err := workspace.TicketPage(text, "", 16384); if err != nil { return nil, err }; if next != "" { page += "\nNext page: call ticket_page with cursor " + next }; return []ResourceContents{TextResourceContents{URI: request.Params.URI, MIMEType: "text/plain", Text: page}}, nil
}

// 📄️ticketPage serves a bounded continuation of the ticket resource.
func (repository *mcpRepository) ticketPage(ctx context.Context, request CallToolRequest) (*CallToolResult, error) {
 cursor, err := requireStringArg(getArgs(request), "cursor"); if err != nil { return nil, err }; text, err := repository.ticketListing(ctx); if err != nil { return nil, err }; page, next, err := workspace.TicketPage(text, cursor, 16384); if err != nil { return nil, err }; data, err := json.Marshal(map[string]string{"text": page, "nextCursor": next}); if err != nil { return nil, err }; return textResult(string(data)), nil
}

// 🔶️handleTicketResource holds the data fields for a handleTicketResource record.
func (repository *mcpRepository) handleTicketResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	id := model.UriToId(request.Params.URI)
	if id == "" {
		return nil, fmt.Errorf("invalid ticket URI: %s", request.Params.URI)
	}
	// Parse ticket ID to extract year/month/day/slug
	year, month, day, slug := ticketspkg.TicketIdToParts(id)
	if slug == "" {
		return nil, fmt.Errorf("invalid ticket ID: %s", id)
	}

	query := `query Ticket($year: Int!, $month: Int!, $day: Int!, $slug: String!) { ticket(year: $year, month: $month, day: $day, slug: $slug) { id slug title status prompt interactions { prompt dates { started finished } } } }`
	result, err := repository.query(ctx,query, map[string]interface{}{"year": year, "month": month, "day": day, "slug": slug})
	if err != nil {
		return nil, err
	}
	yaml, err := languagespkg.JsonToYaml(result)
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "text/plain",
			Text:     yaml,
		},
	}, nil
}

func (repository *mcpRepository) handleGoalsResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	goals, err := repository.repo.GetGoals()
	if err != nil {
		return nil, err
	}
	bytes, err := json.Marshal(goals)
	if err != nil {
		return nil, err
	}
	yaml, err := languagespkg.JsonToYaml(string(bytes))
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "text/plain",
			Text:     yaml,
		},
	}, nil
}

// ⛳️handleGoalResource holds the data fields for a handleGoalResource record.
func (repository *mcpRepository) handleGoalResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	id := model.UriToId(request.Params.URI)
	if id == "" {
		return nil, fmt.Errorf("invalid goal URI: %s", request.Params.URI)
	}
	// Convert emoji goal ID back to goal path
	goalPath := model.ComposeIDToGoalPath(id)
	goals, err := repository.repo.GetGoals()
	if err != nil {
		return nil, err
	}
	for _, g := range goals {
		if g.ID == goalPath {
			bytes, err := json.Marshal(g)
			if err != nil {
				return nil, err
			}
			yaml, err := languagespkg.JsonToYaml(string(bytes))
			if err != nil {
				return nil, err
			}
			return []ResourceContents{
				TextResourceContents{
					URI:      request.Params.URI,
					MIMEType: "text/plain",
					Text:     yaml,
				},
			}, nil
		}
	}
	return nil, fmt.Errorf("goal not found: %s", goalPath)
}

// 🔹️handlePoliciesResource holds the data fields for a handlePoliciesResource record.
func (repository *mcpRepository) handlePoliciesResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	query := `query Policies { repo { policies { id description breachs { id } } } }`
	result, err := repository.query(ctx,query, nil)
	if err != nil {
		return nil, err
	}
	yaml, err := languagespkg.JsonToYaml(result)
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "text/plain",
			Text:     yaml,
		},
	}, nil
}

// 📜️handlePolicyResource holds the data fields for a handlePolicyResource record.
func (repository *mcpRepository) handlePolicyResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	id := model.UriToId(request.Params.URI)
	if id == "" {
		return nil, fmt.Errorf("invalid policy URI: %s", request.Params.URI)
	}
	query := `query Policy($id: String!) { policy(id: $id) { id description breachs { id } } }`
	result, err := repository.query(ctx,query, map[string]interface{}{"id": id})
	if err != nil {
		return nil, err
	}
	yaml, err := languagespkg.JsonToYaml(result)
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "text/plain",
			Text:     yaml,
		},
	}, nil
}

// 🔸️handleStatutesResource holds the data fields for a handleStatutesResource record.
func (repository *mcpRepository) handleStatutesResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	query := `query Statutes { repo { statutes { id priority autofixable reason solution } } }`
	result, err := repository.query(ctx,query, nil)
	if err != nil {
		return nil, err
	}
	yaml, err := languagespkg.JsonToYaml(result)
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "text/plain",
			Text:     yaml,
		},
	}, nil
}

// 🔺️handleStatuteResource holds the data fields for a handleStatuteResource record.
func (repository *mcpRepository) handleStatuteResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	id := model.UriToId(request.Params.URI)
	if id == "" {
		return nil, fmt.Errorf("invalid statute URI: %s", request.Params.URI)
	}
	query := `query Statute($id: String!) { statute(id: $id) { id priority autofixable reason solution } }`
	result, err := repository.query(ctx,query, map[string]interface{}{"id": id})
	if err != nil {
		return nil, err
	}
	yaml, err := languagespkg.JsonToYaml(result)
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "text/plain",
			Text:     yaml,
		},
	}, nil
}

// 🤝️handleContributorsResource holds the data fields for a handleContributorsResource record.
func (repository *mcpRepository) handleContributorsResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	query := `query Contributors { repo { contributors { id emails name contributions { checkpoints { id } tickets { id } } } } }`
	result, err := repository.query(ctx,query, nil)
	if err != nil {
		return nil, err
	}
	yaml, err := languagespkg.JsonToYaml(result)
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "text/plain",
			Text:     yaml,
		},
	}, nil
}

// 🔻️handleContributorResource holds the data fields for a handleContributorResource record.
func (repository *mcpRepository) handleContributorResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	id := model.UriToId(request.Params.URI)
	if id == "" {
		return nil, fmt.Errorf("invalid contributor URI: %s", request.Params.URI)
	}
	query := `query Contributor($id: String!) { contributor(id: $id) { id emails name contributions { checkpoints { id } tickets { id } } } }`
	result, err := repository.query(ctx,query, map[string]interface{}{"id": id})
	if err != nil {
		return nil, err
	}
	yaml, err := languagespkg.JsonToYaml(result)
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "text/plain",
			Text:     yaml,
		},
	}, nil
}

// 💾️handleCheckpointsResource holds the data fields for a handleCheckpointsResource record.
func (repository *mcpRepository) handleCheckpointsResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	query := `query Checkpoints { repo { checkpoints { id sha title date } } }`
	result, err := repository.query(ctx,query, nil)
	if err != nil {
		return nil, err
	}
	yaml, err := languagespkg.JsonToYaml(result)
	if err != nil {
		return nil, err
	}
	return []ResourceContents{
		TextResourceContents{
			URI:      request.Params.URI,
			MIMEType: "text/plain",
			Text:     yaml,
		},
	}, nil
}

func (repository *mcpRepository) handleCheckpointResource(ctx context.Context, request ReadResourceRequest) ([]ResourceContents, error) {
	return nil, fmt.Errorf("checkpoint resource not implemented")
}

// #endregion 🏬️Mcp Resources Handlers

// #endregion 🔌️Mcp Surface
