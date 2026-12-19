Feature: Heating and cooling finger exercise
  Scenario: Bilingual assignment that fixes only geometry and output
    Given the tiny home in Hannover with an air-source heat pump and ordinary insulating glazing
    When the German and English assignment sources are published
    Then each opens with a cover axonometry that shows the tiny home with staffage and without dimensions, labels or hidden edges
    And each recommends working directly in Grasshopper
    And each draws the tiny home on the geometry page as a technical axonometry with dimensions and states the exact envelope, south window, east sliding door and canopy coordinates
    And neither language addresses the reader: the German text is impersonal and the English text has no you or we
    And both share the headings Brief, Given, Not Given, Geometry, Calculation and Submission with the paragraphs Heating, Cooling and Recommendations for Grasshopper
    And each opens with the assignment cover: four facts, the NGS partner window and the shared LUH logo, which also sits in the footer
    And the submission table groups the CSV file under models and data, and its file name is set in monospace
    And the heating demand per floor area is given in kWh/(m²·a) and every table's column fractions sum to one
    And each lists the exact rows of the CSV template and its file format
    And no concrete energy value is prescribed
    And each names the Stud.IP upload folder, the submission file name, the template, the reference solution and the deadline Friday 10:00
  Scenario: Geometric consistency
    Given the language-neutral geometry cases
    When the expressions are evaluated independently with mathjs
    Then the results agree with the declared expected values
