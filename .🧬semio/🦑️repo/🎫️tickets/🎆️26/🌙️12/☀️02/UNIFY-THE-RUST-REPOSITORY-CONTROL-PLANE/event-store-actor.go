package main

import (
	"bufio"
	"context"
	"errors"
	"fmt"
	"os"
	"strconv"
	"strings"

	events "github.com/usalu/semio/repo/events"
)

func main() {
	args := os.Args[1:]
	store := events.Store{Path: args[1]}
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	report := func(progress events.Progress) {
		if progress.Step != args[4] {
			return
		}
		fmt.Println("phase", progress.Step)
		line, _ := bufio.NewReader(os.Stdin).ReadString('\n')
		if strings.TrimSpace(line) != "continue" {
			cancel()
		}
	}
	var records []events.StoreEvent
	var err error
	switch args[0] {
	case "replay":
		records, err = store.Replay(ctx, report)
	case "noop":
		records, err = store.Append(ctx, nil, report)
	case "append":
		count, parseErr := strconv.Atoi(args[3])
		if parseErr != nil {
			panic(parseErr)
		}
		records, err = store.Append(ctx, []events.Input{{ID: args[2], Kind: "fixture", Data: strings.Repeat("x", count)}}, report)
	default:
		panic("unknown operation")
	}
	if errors.Is(err, context.Canceled) {
		fmt.Println("cancelled")
		os.Exit(130)
	}
	if err != nil {
		fmt.Println("error", err)
		os.Exit(1)
	}
	ids := make([]string, len(records))
	for index, record := range records {
		ids[index] = record.ID
	}
	fmt.Printf("ok %s\n", strings.Join(ids, ","))
}
