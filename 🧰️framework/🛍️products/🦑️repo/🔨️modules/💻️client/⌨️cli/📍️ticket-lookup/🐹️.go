// #region 🧲️Header

// 2025-2026 Ueli Saluz <ueli@semio-tech.com>

// Ticket paths, lookup, and checkpoint file access.

// #endregion 🧲️Header

package client

import (
	"fmt"
	"path/filepath"
	"sort"
	"strings"
)

// 🎫️GetTicketsDir MUST return the stored value without modification.
// 📖️GetTicketsDir returns the tickets dir of the value.
func GetTicketsDir() string {
	return filepath.Join(GetRepoMetaDir(), "🎫️tickets")
}

// 🏪️GetTicketPath MUST return the stored value without modification.
// 📦️GetTicketPath returns the ticket path of the value.
func GetTicketPath(year, month, day int, slug string) string {
	return filepath.Join(GetTicketsDir(), FormatYearDir(year), FormatMonthDir(month), FormatDayDir(day), slug)
}

// 🛤️GetTicketJsonPath MUST return the stored value without modification.
// ⬛️GetTicketJsonPath returns the ticket json path of the value.
func GetTicketJsonPath(year, month, day int, slug string) string {
	return filepath.Join(GetTicketPath(year, month, day, slug), "🎫️ticket.json")
}

// 💿️normalizeTicketKeyword holds the data fields for a normalizeTicketKeyword record.
func normalizeTicketKeyword(value string) string {
	return strings.ToUpper(strings.TrimSpace(value))
}

// 🔷️hasTicketKeyword holds the data fields for a hasTicketKeyword record.
func hasTicketKeyword(text, keyword string) bool {
	return strings.Contains(strings.ToUpper(text), keyword)
}

// 🎯️FindTicketBySlug MUST return nil when no match is found.
// 🔎️FindTicketBySlug searches for and returns the matching ticket by slug.
func FindTicketBySlug(slug string) (*Ticket, error) {
	tickets, err := ListTickets(nil, nil, nil)
	if err != nil {
		return nil, err
	}
	for i := len(tickets) - 1; i >= 0; i-- {
		t := tickets[i]
		if t.Slug == slug || filepath.Base(t.Slug) == slug {
			return &t, nil
		}
	}
	return nil, fmt.Errorf("ticket not found: %s", slug)
}

// 🧪️LatestTicket MUST complete the operation and return consistent results.
func LatestTicket() (*Ticket, error) {
	tickets, err := ListTickets(nil, nil, nil)
	if err != nil {
		return nil, err
	}
	if len(tickets) == 0 {
		return nil, fmt.Errorf("no tickets found")
	}
	sort.Slice(tickets, func(i, j int) bool {
		if tickets[i].Year != tickets[j].Year {
			return tickets[i].Year > tickets[j].Year
		}
		if tickets[i].Month != tickets[j].Month {
			return tickets[i].Month > tickets[j].Month
		}
		if tickets[i].Day != tickets[j].Day {
			return tickets[i].Day > tickets[j].Day
		}
		return tickets[i].GetDateStarted().After(tickets[j].GetDateStarted())
	})
	return &tickets[0], nil
}

// 🔶️shouldContinueTicket holds the data fields for a shouldContinueTicket record.
func shouldContinueTicket(prompt string) bool {
	return hasTicketKeyword(prompt, "CONTINUE")
}

// 🔹️shouldSkipTicket holds the data fields for a shouldSkipTicket record.
func shouldSkipTicket(prompt string) bool {
	return hasTicketKeyword(prompt, "NOTICKET")
}

// 🔻️CountLines MUST complete the operation and return consistent results.
func CountLines(content string) int {
	if content == "" {
		return 0
	}
	return strings.Count(content, "\n") + 1
}

// 📄️CountLinesInFile MUST complete the operation and return consistent results.
func CountLinesInFile(path string) int {
	content, err := ReadTextFile(path)
	if err != nil {
		return 0
	}
	return CountLines(content)
}

// 💾️CountLinesAtCheckpoint MUST complete the operation and return consistent results.
func CountLinesAtCheckpoint(checkpoint, filePath string) int {
	stdout, _, exitCode := ExecCommand("git", []string{"show", fmt.Sprintf("%s:%s", checkpoint, filePath)}, "")
	if exitCode != 0 {
		return 0
	}
	return CountLines(stdout)
}

// ❌️ReadTextFileAtCheckpoint MUST return the text file at checkpoint content or an error if unavailable.
// ✔️ReadTextFileAtCheckpoint reads and returns text file at checkpoint from the source.
func ReadTextFileAtCheckpoint(checkpoint, filePath string) (string, error) {
	if checkpoint == "" {
		return ReadTextFile(filepath.Join(rootDir, filePath))
	}
	stdout, stderr, exitCode := ExecCommand("git", []string{"show", fmt.Sprintf("%s:%s", checkpoint, filePath)}, "")
	if exitCode != 0 {
		return "", fmt.Errorf("git show failed: %s", strings.TrimSpace(stderr))
	}
	return stdout, nil
}

// ✔️ListFilesAtCheckpoint MUST return all available files at checkpoint entries.
// 🔢️ListFilesAtCheckpoint returns a list of files at checkpoint entries.
func ListFilesAtCheckpoint(checkpoint string) ([]string, error) {
	if checkpoint == "" {
		files, err := ScopeToFiles(Scope{Kind: ScopeRepo}, GetTechnologies())
		if err != nil {
			return nil, err
		}
		return files, nil
	}
	stdout, stderr, exitCode := ExecCommand("git", []string{"ls-tree", "-r", "--name-only", checkpoint}, "")
	if exitCode != 0 {
		return nil, fmt.Errorf("git ls-tree failed: %s", strings.TrimSpace(stderr))
	}
	var files []string
	for _, line := range strings.Split(strings.TrimSpace(stdout), "\n") {
		if line == "" {
			continue
		}
		files = append(files, strings.TrimSpace(line))
	}
	files = filterConsideredFiles(files)
	files = filterGitIgnored(files)
	return files, nil
}

// 📰️formatPromptHeading holds the data fields for a formatPromptHeading record.
func formatPromptHeading(body string) string {
	if body == "" {
		return "# 🤖️ Prompt"
	}
	return "# 🤖️ Prompt\n\n" + body
}

// 📋️formatSummaryHeading holds the data fields for a formatSummaryHeading record.
func formatSummaryHeading(body string) string {
	if body == "" {
		return "# 🔍️ Summary"
	}
	return "# 🔍️ Summary\n\n" + body
}

// 📑️replaceSectionContent holds the data fields for a replaceSectionContent record.
func replaceSectionContent(content, sectionHeading, newContent string) string {
	idx := strings.Index(content, sectionHeading)
	if idx == -1 {
		return content
	}
	before := content[:idx]
	after := content[idx+len(sectionHeading):]

	nextHeading := strings.Index(after, "\n## ")
	if nextHeading == -1 {

		return strings.TrimRight(before, "\n") + "\n\n" + sectionHeading + "\n\n" + newContent + "\n"
	}

	rest := after[nextHeading:]
	return strings.TrimRight(before, "\n") + "\n\n" + sectionHeading + "\n\n" + newContent + rest
}

// 📏️Requirements: Accept repo-relative paths, absolute paths, repo file URIs, and file artifact IDs.
// Docs: Used by ticket close to map file identifiers to repo paths.
// 📝️normalizeTicketFileInput holds the data fields for a normalizeTicketFileInput record.
func normalizeTicketFileInput(filePath string) string {
	normalized := strings.TrimSpace(filePath)
	if normalized == "" {
		return ""
	}
	if strings.HasPrefix(normalized, "repo://") {
		id := UriToId(normalized)
		if id != "" {
			path := IdToPath(id)
			if path != "" {
				return normalizeRepoPath(path)
			}
		}
	}
	if strings.HasPrefix(normalized, "file://") {
		path := strings.TrimPrefix(normalized, "file://")
		return normalizeRepoPath(path)
	}
	if filepath.IsAbs(normalized) || strings.ContainsAny(normalized, `/\`) || filepath.Ext(normalized) != "" {
		return normalizeRepoPath(normalized)
	}
	uri := IdToUri(normalized)
	if uri != "" && strings.HasPrefix(uri, "repo://") {
		id := UriToId(uri)
		if id != "" {
			path := IdToPath(id)
			if path != "" {
				return normalizeRepoPath(path)
			}
		}
	}
	ctx := NewCodebaseContext()
	ctx.LoadBundles()
	if err := ctx.LoadFiles(); err == nil {
		for _, file := range ctx.Files {
			if FileHeaderId(file) == normalized {
				return normalizeRepoPath(file)
			}
		}
	}
	return normalizeRepoPath(normalized)
}

// 💿️normalizeTicketFileInputs holds the data fields for a normalizeTicketFileInputs record.
func normalizeTicketFileInputs(files []string) []string {
	if len(files) == 0 {
		return files
	}
	filtered := make([]string, 0, len(files))
	seen := make(map[string]struct{}, len(files))
	for _, filePath := range files {
		normalized := normalizeTicketFileInput(filePath)
		if normalized == "" {
			continue
		}
		if _, ok := seen[normalized]; ok {
			continue
		}
		seen[normalized] = struct{}{}
		filtered = append(filtered, normalized)
	}
	return filtered
}

// 🧹️FilterTicketWorkspaceFiles MUST return only entries that match the filter criteria.
// 🗺️FilterTicketWorkspaceFiles returns the subset of ticket workspace files matching the criteria.
func FilterTicketWorkspaceFiles(ticket *Ticket, files []string) []string {
	if ticket == nil {
		return files
	}
	if len(files) == 0 {
		return files
	}
	if ticket.FolderPath == "" {
		return files
	}
	relative := NormalizePath(ticket.FolderPath)
	if filepath.IsAbs(ticket.FolderPath) {
		relative = GetRelativePath(ticket.FolderPath)
	}
	relative = strings.TrimPrefix(relative, "./")
	if relative == "" {
		return files
	}
	filtered := make([]string, 0, len(files))
	for _, filePath := range files {
		normalized := NormalizePath(filePath)
		if filepath.IsAbs(filePath) {
			normalized = GetRelativePath(filePath)
		}
		normalized = strings.TrimPrefix(normalized, "./")
		if normalized == relative || strings.HasPrefix(normalized, relative+"/") {
			continue
		}
		filtered = append(filtered, filePath)
	}
	return filtered
}
