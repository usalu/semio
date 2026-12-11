import { afterEach, expect, it } from 'vitest';
import { createElement } from 'react';
import { fireEvent } from '@semio-tech/ui-react/test';
import { UiDocumentStore } from '/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📃️UiDocumentStore/🟦️.tsx';
import { registerTreeMenuTests } from '/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/🪟️tree-windows/🖱️menu/🟦️.tsx';
const node = (id: number, key: string, component: any, children: number[] = []) => ({ id, key, component, children, layout: { kind: 'leaf', width: 'hug', height: 'hug' }, style: { variant: 'plain', size: 'md', density: 'standard', tone: 'neutral', emphasis: 'regular' }, activity: 'idle', disabled: false, transition: null, accessibility: { label: null, description: null, live: 'off', shortcut: null, hidden: false }, bindings: [], menu: null });
const treeItem = (id: number, key: string, label: string, extra: any = {}) => node(id,key,{ type: 'treeItem', label, description: null, icon: null, defaultOpen: null, draggable: null, dragData: null, dimmed: null, selected: null, window: null, granularity: null, rowActions: [], target: null, ...extra });
await registerTreeMenuTests({ afterEach, expect, it, createElement, node, treeItem, UiDocumentStore, fireEvent } as any);
