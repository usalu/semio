
// 🤝️TestCommentVectorsAgainstGoScanner holds the shared comment vectors against this scanner: every comment the rule reports is one this scanner reports too.
// Cases marked beyondGo hold literals (regular expressions, lifetimes) this scanner does not lex.
func TestCommentVectorsAgainstGoScanner(t *testing.T) {
	data, err := os.ReadFile(sandbox.OriginPath("..", "..", "🧪️tests", "🧫️fixtures", "📏️rule-findings", "🔣️vectors.json"))
	if err != nil {
		t.Fatalf("read shared comment vectors: %v", err)
	}
	var vectors struct {
		Comment []struct {
			Name     string `json:"name"`
			BeyondGo bool   `json:"beyondGo"`
			Path     string `json:"path"`
			Content  string `json:"content"`
			Findings []struct {
				Statute string `json:"statute"`
				Line    int    `json:"line"`
			} `json:"findings"`
		} `json:"comment"`
	}
	if err := json.Unmarshal(data, &vectors); err != nil {
		t.Fatalf("parse shared comment vectors: %v", err)
	}
	for _, scenario := range vectors.Comment {
		language := languages.GetLanguage(scenario.Path)
		if language == nil || scenario.BeyondGo {
			continue
		}
		observed := map[string]bool{}
		for _, breach := range language.ScanComments(&PolicyContext{}, scenario.Path, scenario.Content, strings.Split(scenario.Content, "\n")) {
			observed[fmt.Sprintf("%s:%d", breach.Kind, breach.Line)] = true
		}
		for _, finding := range scenario.Findings {
			if !observed[fmt.Sprintf("%s:%d", finding.Statute, finding.Line)] {
				t.Errorf("%s %s: the Go scanner does not report %s at line %d", scenario.Path, scenario.Name, finding.Statute, finding.Line)
			}
		}
	}
}
