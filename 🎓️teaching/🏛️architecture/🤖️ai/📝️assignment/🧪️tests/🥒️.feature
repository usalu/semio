Feature: Large language models finger exercise
  Scenario: Bilingual assignment that examines one thesis with three prompts
    Given the thesis that an energy-efficient, solid reinforced-concrete single-family house without thermal insulation can be built in Oulu
    When the German and English assignment sources are published
    Then each opens with a cover axonometry of the modelled concrete house with staffage
    And each states the task with a neutral, a positive and a negative prompt and the aim to understand the LLM as a tool
    And each has two pages per prompt: a prompt box asking for platform, subscription, LLM, version, date, reasoning effort and proof target that fills the rest of the first page and a chain of arguments box that fills the whole second page
    And each contains the logic digression with predicates, domain and the sentence groups A, B, C and the two insufficient sentences
    And the thesis stands directly under its heading without a quotation window
    And neither language addresses the reader: the German text is impersonal, treats Prompt as feminine and the English text has no you or we
    And both share the same heading tree from the brief with thesis, equivalent formulations and submission to the logic digression
    And the cover lists module, programme and semester and the shared LUH logo, which also sits in the footer
  Scenario: General logical equivalences
    Given the twenty named laws over P, Q, R and the quantified predicates F, G in the cases
    When both sides of every law are evaluated in every situation with up to three elements with our own evaluator and independently with mathjs
    Then both evaluations agree and both sides are equal
    And every law has a formula in the shared logic source that both languages display with its name at the beginning of the logic digression
  Scenario: Logical equivalence of the proof targets
    Given the language-neutral sentences with domain, quantifier, negation and body
    When every sentence is evaluated in every world of up to three designs with our own evaluator and independently with mathjs
    Then both evaluations agree
    And every sentence of group A equals the conjecture, every sentence of groups B and C equals its negation and the two insufficient sentences equal neither
    And every sentence has a formula in the shared logic source that both languages display
    And every numbered sentence is a bordered cell of the Print class with its number chip on the border
