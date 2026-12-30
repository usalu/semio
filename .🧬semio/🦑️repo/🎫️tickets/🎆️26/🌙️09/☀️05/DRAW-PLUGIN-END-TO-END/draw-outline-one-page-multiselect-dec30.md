# One-page selection outline

A one-page drawing with multiple outline rows had neither the visible outline trigger nor the Select multiple toggle, because both were coupled to pagination. The mounted accessibility query reproduced the missing trigger (20261230T071218505Z-11394-t7yovl).

The common outline now exposes the existing trigger for a multi-row page and offers the same localized toggle on focus; previous/next buttons remain pagination-only. Activating an option returns focus to the list so a touch or pointer press after the toggle does not leave focus on the button. The focus regression was separately red (20261230T071315567Z-75496-57qiip). The language-neutral fixture expects two invertive selections followed by a replace after the toggle is turned off.

The mounted outline suite passed 8/8 (20261230T071340219Z-5066-q2qc6w), covering one-page mode, existing paginated mode, keyboard actions and page navigation. This is a JSDOM/Testing Library test; actual browser touch and assistive-technology behavior were not exercised.
