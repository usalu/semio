// #region 🧲️Header

// 🥼️ 🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔳️ButtonGroup/📖️stories/🧪️.story.tsx

// 2025 Ueli Saluz <ueli@semio-tech.com>

// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.

// #endregion 🧲️Header

import { ButtonGroup, ButtonGroupItem } from "@semio-tech/ui-react";
import { createIconComponent } from "@semio-tech/ui-react";
import type { Meta, StoryObj } from "../../../🧪️tests/📚️storybook-types/🟦️.ts";
import { registerUiTranslationBundles } from "@semio-tech/ui/i18n";

registerUiTranslationBundles({
  en: { translation: { "button-group-default": "Views" } },
  de: { translation: { "button-group-default": "Ansichten" } },
});

// 🔘️#region 🧵️ButtonGroup
const Box = createIconComponent("box");
const List = createIconComponent("list");
const Network = createIconComponent("network");

const meta = {
  title: "🖱️ui⚛️react/ButtonGroup",
  component: ButtonGroup,
  parameters: {
    layout: "centered",
  },
  tags: ["autodocs"],
} satisfies Meta<typeof ButtonGroup>;

export default meta;

type Story = StoryObj<typeof meta>;

export const Default: Story = {
  args: {
    id: "button-group-default",
    showLabel: true,
    children: null,
  },
  render: (args) => (
    <ButtonGroup {...args}>
      <ButtonGroupItem id="button-group-default-model" icon={<Box />} onClick={() => {}} />
      <ButtonGroupItem id="button-group-default-diagram" icon={<Network />} onClick={() => {}} />
      <ButtonGroupItem id="button-group-default-details" icon={<List />} onClick={() => {}} />
    </ButtonGroup>
  ),
};

// #endregion 🧵️ButtonGroup
