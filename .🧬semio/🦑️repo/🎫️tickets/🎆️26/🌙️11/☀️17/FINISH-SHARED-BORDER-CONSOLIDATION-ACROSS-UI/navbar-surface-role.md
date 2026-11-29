# Navbar Surface Roles

The React shell places a single Editor/Viewer control in the desktop and mobile navbars whenever the current document can switch between roles. The desktop buttons show their localized labels and the mobile buttons use compact icons with localized accessible names. The active button carries the current app ID, and the active Viewer also carries the localized read-only description.

Apps without a switch keep their role label. The navbar omits the standard `edit` mode for an editor and `view` mode for a viewer. It retains distinct mode labels, such as Curation, and keeps controls for choosing among multiple modes. The mobile App panel still provides example and mode selection.

Five fixture-driven rendering cases passed using React and jsdom. The centered-band suite passed 22 cases, and the surface-switch suite passed eight cases including shortcut dispatch and disabled states. Browser checks on Drawing and PDF exercised both role-switch directions on desktop and mobile.

The retained browser fixture exercises the production role-control renderer and navbar composition with stubbed session data. At a viewport width of 375 CSS pixels, each role button measured 32 CSS pixels in both Drawing and PDF. The buttons' adjacent edges coincided exactly. The browser also verified both switch directions at 768 and 1440 CSS pixels.
