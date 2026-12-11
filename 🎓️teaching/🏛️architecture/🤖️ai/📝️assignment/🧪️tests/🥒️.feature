Feature: Large language models finger exercise
  Scenario: Bilingual assignment that examines one thesis with three prompts
    Given the thesis that an energy-efficient massive reinforced concrete single-family house without thermal insulation can be built in Oulu
    When the German and English assignment sources are published
    Then each opens with a cover axonometry of the modelled concrete house with staffage
    And each states the task with a neutral, a positive and a negative prompt and the aim to understand the LLM as a tool
    And each has one page per prompt with a prompt box and the rest of the page for the chain of arguments
    And each contains the logic digression with predicates, domain and the sentence groups A, B, C and the two insufficient sentences
    And the German text addresses the student informally
  Scenario: Logical equivalence of the proof targets
    Given the language-neutral sentences with domain, quantifier, negation and body
    When every sentence is evaluated in every world of up to three designs with our own evaluator and independently with mathjs
    Then both evaluations agree
    And every sentence of group A equals the conjecture, every sentence of groups B and C equals its negation and the two insufficient sentences equal neither
    And every sentence has a formula in the shared logic source that both languages display
