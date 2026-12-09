@capability-repo-workspace-hidden-console
@oracle-python-subprocess-hidden-console
@comparison-ordered-json-v1
Feature: Registered tools such as git open no console window on Windows
  A registered tool command is exec.Command with the registry's resolution and environment. On Windows
  it must also start without a console window: CREATE_NO_WINDOW, the value of the Win32 process creation
  flags, and a hidden window. On every other system the command keeps its default process attributes.
  The Python standard library states the same contract independently: `subprocess.CREATE_NO_WINDOW`
  and `subprocess.SW_HIDE` on Windows, and the untouched defaults of `subprocess.Popen` elsewhere.

  @id-tool-command-is-hidden
  @level-fundamental
  @mode-conformance
  Scenario: A registered tool command is hidden
    Given a command made for a registered tool
    When the workspace builds it
    Then Windows starts it with CREATE_NO_WINDOW and a hidden window, and Unix leaves it unchanged
