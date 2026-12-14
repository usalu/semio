# WGPU Input Presenter Compile

The bank check run 20261212T155446505Z-95003-83yofl stopped in semio-ui-wgpu-paint because its input painting code invoked UiInputNode::idle_presentation, which does not exist in the live declaration or shared UI input contract. The two calls were removed from the common retained input painter. The existing date display, number formatting, file chrome, value/placeholder and live edit paths remain the actual presentation sources, with empty coloring based on value or active edit.

Rustfmt parsed the edited source in run 20261212T155805167Z-97434-6mqva5. No native build or test was started; parent owns the recaptured compiler rerun.
