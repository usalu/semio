// #region 🧲️Header

// 🥼️ 🧰️framework/🔨️modules/🖱️ui/📖️stories/🎭️radio/🧪️.story.tsx

// 2026 Ueli Saluz <ueli@semio-tech.com>

// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.

// #endregion 🧲️Header

// #region 🔌️Adapters
import { Radio, RadioGroup } from "@semio-tech/ui-react";
import type { Meta, StoryObj } from "../../🧪️tests/📚️storybook-types/🟦️.ts";
// #endregion 🔌️Adapters

// #region 🔘️Radio
const meta = {
  title: "🖱️ui⚛️react/Radio",
  component: Radio,
  parameters: { layout: "centered" },
  tags: ["autodocs"],
} satisfies Meta<typeof Radio>;

export default meta;

type Story = StoryObj<typeof meta>;

const args = { value: "easy", label: "Easy" };

/** 🔘️ Square marks in cells that share one hairline; the chosen cell carries the active border. */
export const Default: Story = {
  args,
  render: () => (
    <RadioGroup aria-label="Level" defaultValue="easy" className="w-72">
      <Radio value="easy" label="Easy" description="Short tasks, no time limit" />
      <Radio value="hard" label="Hard" description="Long tasks, timed" />
      <Radio value="expert" label="Expert" disabled reason="Unlocks after Hard" />
    </RadioGroup>
  ),
};

/** ↔️ A row of cells; arrow keys follow the reading direction. */
export const Horizontal: Story = {
  args,
  render: () => (
    <RadioGroup aria-label="Identity" orientation="horizontal" wrap defaultValue="guest" className="w-96">
      <Radio value="guest" label="Guest" />
      <Radio value="member" label="Member" />
      <Radio value="coach" label="Coach" />
    </RadioGroup>
  ),
};
// #endregion 🔘️Radio
