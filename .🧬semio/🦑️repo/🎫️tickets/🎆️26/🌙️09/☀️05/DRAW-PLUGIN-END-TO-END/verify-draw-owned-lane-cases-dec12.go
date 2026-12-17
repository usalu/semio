// 🧮 Validates the portable Draw lane fixture using Go's FNV-1a and UTF-8 libraries.
package main

import (
	"encoding/json"
	"fmt"
	"hash/fnv"
	"os"
	"strings"
	"unicode/utf8"
)

type segment struct {
	End int
	Digest string
}

type laneCase struct {
	PrefixA int
	Suffix string
	Digest string
	Segments []segment
}

func digest(data []byte) string {
	hash := fnv.New64a()
	_, _ = hash.Write(data)
	return fmt.Sprintf("%016x", hash.Sum64())
}

func main() {
	data, err := os.ReadFile(os.Args[1])
	if err != nil {
		panic(err)
	}
	var cases []laneCase
	if err := json.Unmarshal(data, &cases); err != nil {
		panic(err)
	}
	const maximum = 4 << 20
	for _, test := range cases {
		input := []byte(strings.Repeat("a", test.PrefixA) + test.Suffix)
		if digest(input) != test.Digest {
			panic("lane digest mismatch")
		}
		end := 0
		for _, expected := range test.Segments {
			start := end
			end = min(start + maximum - 3, len(input))
			for end < len(input) && !utf8.RuneStart(input[end]) {
				end++
			}
			if end != expected.End || end - start > maximum || !utf8.Valid(input[start:end]) || digest(input[start:end]) != expected.Digest {
				panic("segment extent or digest mismatch")
			}
		}
		if end != len(input) {
			panic("segment coverage mismatch")
		}
	}
	fmt.Printf("Verified %d Draw lane cases using hash/fnv and unicode/utf8.\n", len(cases))
}
