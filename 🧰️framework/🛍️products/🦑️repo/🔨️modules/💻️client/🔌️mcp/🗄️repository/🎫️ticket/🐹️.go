package main

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"path/filepath"
	"strconv"
	"strings"
	"unicode/utf16"
	"unicode/utf8"

	"github.com/usalu/semio/repo/model"
	"github.com/usalu/semio/repo/tickets"
	"github.com/usalu/semio/repo/workspace"
)

func ticketPageTemplate() ResourceTemplate {
	return ResourceTemplate{
		URITemplate: "repo://tickets/page{?year,month,day,limit,cursor}",
		Name:        "tickets-page",
		Description: "Live page of dated ticket records. Select a year, optionally a month and a day. Pass nextCursor with the same date scope to continue. Changes before the cursor appear on a new traversal.",
		MIMEType:    "application/json",
	}
}

type datedTicketPage struct {
	date            [3]*int
	dateText, scope string
	limit           int
	after           *tickets.TicketID
}

func ticketPageNumber(value string) (int, bool) {
	for _, character := range value {
		if character < '0' || character > '9' {
			return 0, false
		}
	}
	number, err := strconv.Atoi(value)
	return number, err == nil
}

func ticketPageDay(year, month, day int) bool {
	maximum := 31
	switch month {
	case 2:
		maximum = 28
		if year%4 == 0 {
			maximum++
		}
	case 4, 6, 9, 11:
		maximum = 30
	}
	return month >= 1 && month <= 12 && day >= 1 && day <= maximum
}

func ticketPageKey(path string) (*tickets.TicketID, bool) {
	segments := strings.SplitN(path, "/", 4)
	if len(segments) != 4 || !utf8.ValidString(path) || len(utf16.Encode([]rune(path))) > 256 {
		return nil, false
	}
	var date [3]int
	for index := range date {
		value, valid := ticketPageNumber(segments[index])
		if !valid || len(segments[index]) != 2 {
			return nil, false
		}
		date[index] = value
	}
	if !ticketPageDay(date[0], date[1], date[2]) {
		return nil, false
	}
	for _, slug := range strings.Split(segments[3], "/") {
		if slug == "" || strings.HasPrefix(slug, ".") || strings.HasSuffix(slug, ".") || strings.HasSuffix(slug, " ") ||
			strings.ContainsAny(slug, `\:<>"|?*`) || strings.ContainsFunc(slug, func(r rune) bool { return r < 32 || r == 127 }) {
			return nil, false
		}
	}
	id := tickets.NewTicketID(date[0], date[1], date[2], segments[3])
	return &id, true
}

func parseDatedTicketPage(uri, root string) (datedTicketPage, error) {
	var page datedTicketPage
	values, err := inventoryArguments(uri, "invalid ticket page query", "year", "month", "day", "limit", "cursor")
	if err != nil {
		return page, err
	}
	invalid := invalidInventory("invalid ticket date")
	parts := make([]string, 0, 3)
	for index, name := range []string{"year", "month", "day"} {
		value, found := values[name]
		if !found {
			continue
		}
		number, valid := ticketPageNumber(value)
		if !valid {
			return page, invalid
		}
		if index == 0 {
			switch {
			case len(value) == 2 && number <= 99:
			case len(value) == 4 && number >= 2000 && number <= 2099:
				number -= 2000
			default:
				return page, invalid
			}
			parts = append(parts, fmt.Sprintf("%04d", number+2000))
		} else {
			if page.date[index-1] == nil || len(value) > 2 || number < 1 || number > 31 ||
				index == 1 && number > 12 || index == 2 && !ticketPageDay(*page.date[0], *page.date[1], number) {
				return page, invalid
			}
			parts = append(parts, fmt.Sprintf("%02d", number))
		}
		page.date[index] = &number
	}
	page.dateText = strings.Join(parts, "/")
	page.scope = inventoryScope(root, "tickets", page.dateText)
	page.limit, err = inventoryLimit(values, 64, 128)
	if err != nil {
		return page, err
	}
	if cursor, found := values["cursor"]; found {
		key, err := inventoryCursor(page.scope, cursor, 256)
		if err != nil {
			return page, err
		}
		var valid bool
		page.after, valid = ticketPageKey(key)
		if !valid {
			return page, invalidInventory("invalid cursor")
		}
		for index, value := range []int{page.after.Year, page.after.Month, page.after.Day} {
			if page.date[index] != nil && *page.date[index] != value {
				return page, invalidInventory("invalid cursor")
			}
		}
	}
	return page, nil
}

type ticketPageItem struct {
	Path   string `json:"path"`
	Slug   string `json:"slug"`
	Title  string `json:"title"`
	Status string `json:"status"`
	Goal   string `json:"goal"`
}

func (page datedTicketPage) render(items []ticketPageItem, budget int) (string, error) {
	more := len(items) > page.limit
	if more {
		items = items[:page.limit]
	}
	body := struct {
		Version    int              `json:"version"`
		Date       string           `json:"date"`
		Items      []ticketPageItem `json:"items"`
		NextCursor string           `json:"nextCursor,omitempty"`
	}{Version: 1, Date: page.dateText, Items: items}
	tooLarge := &HandlerError{Code: -32010, Message: "ticket page exceeds payload limit"}
	for {
		if more {
			if len(body.Items) == 0 {
				return "", tooLarge
			}
			body.NextCursor = writeInventoryCursor(page.scope, body.Items[len(body.Items)-1].Path)
		}
		var buffer bytes.Buffer
		encoder := json.NewEncoder(&buffer)
		encoder.SetEscapeHTML(false)
		if err := encoder.Encode(body); err != nil {
			return "", err
		}
		text := strings.TrimSuffix(buffer.String(), "\n")
		if len(text) <= budget {
			return text, nil
		}
		if len(body.Items) == 0 {
			return "", tooLarge
		}
		body.Items = body.Items[:len(body.Items)-1]
		more = true
	}
}

func readDatedTicketPage(ctx context.Context, root, uri string, budget int, progress ProgressReporter) (ResourceContent, error) {
	page, err := parseDatedTicketPage(uri, filepath.ToSlash(root))
	if err != nil {
		return ResourceContent{}, err
	}
	if err := progress.Report(ctx, 0, nil, "Scanning ticket records"); err != nil {
		return ResourceContent{}, err
	}
	service := tickets.NewTicketService(tickets.NewTicketLayout(workspace.RepoMetaDirForRoot(root)), tickets.NewFileTicketStore(), nil, nil, nil)
	items := make([]ticketPageItem, 0, page.limit+1)
	var scanned int
	var progressErr error
	service.VisitPage(page.date[0], page.date[1], page.date[2], page.after, func() bool {
		if ctx.Err() != nil {
			return false
		}
		scanned++
		if scanned%256 == 0 {
			progressErr = progress.Report(ctx, float64(scanned), nil, "Scanning ticket records")
		}
		return progressErr == nil
	}, func(ticket *model.Ticket) bool {
		id := tickets.NewTicketID(ticket.Year, ticket.Month, ticket.Day, ticket.Slug)
		path := id.ID()
		if _, valid := ticketPageKey(path); valid {
			items = append(items, ticketPageItem{path, ticket.Slug, ticket.Title, string(ticket.Status), ticket.Goal})
		}
		return len(items) <= page.limit
	})
	if err := ctx.Err(); err != nil {
		return ResourceContent{}, err
	}
	if progressErr != nil {
		return ResourceContent{}, progressErr
	}
	text, err := page.render(items, budget)
	if err != nil {
		return ResourceContent{}, err
	}
	if err := progress.Report(ctx, float64(scanned+1), nil, "Ticket page ready"); err != nil {
		return ResourceContent{}, err
	}
	return ResourceContent{URI: uri, MIMEType: "application/json", Text: text}, nil
}
