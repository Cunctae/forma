const sheet = (css) => {
  const result = new CSSStyleSheet();
  result.replaceSync(css);
  return result;
};

const make = (tag, attributes = {}, ...children) => {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) element.setAttribute(name, value);
  element.append(...children);
  return element;
};

const boxCss = `
  :host { display: inline-block; }
  :host([hidden]) { display: none; }
  .c {
    box-sizing: border-box;
    margin: 0;
    width: var(--_width, auto);
    height: var(--_height, auto);
    padding: var(--_paddingY, 0) var(--_paddingX, 0);
    gap: var(--_gap, 0);
    border: var(--_borderWidth, 0) solid var(--_borderColor, transparent);
    border-radius: var(--_radius, 0);
    background: var(--_background, transparent);
    box-shadow: var(--_shadow, none);
    color: var(--_foreground, inherit);
    font-family: var(--_fontFamily, inherit);
    font-size: var(--_fontSize, inherit);
    font-weight: var(--_fontWeight, inherit);
    transition: all var(--_transition, 0s);
  }
  @media (prefers-reduced-motion: reduce) { .c { transition: none; } }
`;

/** Wraps a native control. Its options become classes, and `mirrored` attributes are passed on. */
class FormaElement extends HTMLElement {
  static options = {};
  static headings = [];
  static mirrored = [];
  static css = '';

  static get observedAttributes() {
    return [...Object.keys(this.options), ...this.mirrored, 'label', 'value', 'checked', 'type', 'name', 'orientation'];
  }

  constructor() {
    super();
    this.internals = this.attachInternals();
    const root = this.attachShadow({ mode: 'open', delegatesFocus: this.constructor.formAssociated });
    root.adoptedStyleSheets = [this.constructor.sheet];
    this.control = this.build(root);
  }

  connectedCallback() { this.update(); }
  attributeChangedCallback() { this.update(); }
  formDisabledCallback() { this.update(); }

  choice(name) {
    const values = this.constructor.options[name];
    const value = this.getAttribute(name);
    return values.includes(value) ? value : values[0];
  }

  update() {
    const { options, mirrored, formAssociated } = this.constructor;
    this.control.className = ['c', ...Object.keys(options).map((name) => `${name}--${this.choice(name)}`)].join(' ');
    for (const name of mirrored) this.pass(name, this.getAttribute(name));
    this.pass('aria-label', this.getAttribute('label'));
    if (formAssociated) this.control.disabled = this.matches(':disabled');
  }

  pass(name, value) {
    if (value === null) this.control.removeAttribute(name);
    else this.control.setAttribute(name, value);
  }
}

class FormaButton extends FormaElement {
  static formAssociated = true;
  static css = '.c { cursor: pointer; } .c:disabled { cursor: default; }';

  build(root) {
    const button = make('button', { type: 'button' }, make('slot'));
    // ponytail: runs before listeners on the host, so their preventDefault() does not stop a submit.
    button.addEventListener('click', () => {
      if (this.getAttribute('type') === 'submit') this.internals.form?.requestSubmit();
      // Called this way because a field named `reset` would hide the form's own method.
      const { form } = this.internals;
      if (form && this.getAttribute('type') === 'reset') HTMLFormElement.prototype.reset.call(form);
    });
    root.append(button);
    return button;
  }

  click() { this.control.click(); }
}

class FormaText extends FormaElement {
  static css = ':host { display: block; } .c { display: block; }';

  build(root) {
    const text = make('span', {}, make('slot'));
    root.append(text);
    return text;
  }

  update() {
    super.update();
    const applies = ([when]) => Object.entries(when).every(([name, value]) => this.choice(name) === value);
    const level = this.constructor.headings.findLast(applies)?.[1] ?? null;
    this.pass('role', level && 'heading');
    this.pass('aria-level', level);
  }
}

class FormaIcon extends FormaElement {
  static css = ':host { line-height: 0; } svg { width: 100%; height: 100%; fill: currentColor; }';

  build(root) {
    const span = make('span', { style: 'display: inline-block' });
    root.append(span);
    return span;
  }

  update() {
    super.update();
    const icon = Object.hasOwn(icons, this.getAttribute('name')) && icons[this.getAttribute('name')];
    this.control.replaceChildren();
    this.pass('role', this.hasAttribute('label') ? 'img' : null);
    this.pass('aria-hidden', this.hasAttribute('label') ? null : 'true');
    if (!icon) return;
    const [width, height, rule, data] = icon;
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    svg.setAttribute('viewBox', `0 0 ${width} ${height}`);
    path.setAttribute('fill-rule', rule);
    path.setAttribute('d', data);
    svg.append(path);
    this.control.append(svg);
  }
}

class FormaAvatar extends FormaElement {
  static css = `
    .c { display: flex; align-items: center; justify-content: center; overflow: hidden; line-height: 1; }
    ::slotted(img) { width: 100%; height: 100%; object-fit: cover; }
  `;

  build(root) {
    const span = make('span', { role: 'img' }, make('slot'));
    root.append(span);
    return span;
  }
}

class FormaCard extends FormaElement {
  static css = ':host { display: block; } .c { display: flex; align-items: center; }';

  build(root) {
    const card = make('div', {}, make('slot'));
    root.append(card);
    return card;
  }
}

class FormaInput extends FormaElement {
  static formAssociated = true;
  static types = ['text', 'email', 'number', 'password', 'search', 'tel', 'url'];
  static mirrored = ['autocomplete', 'inputmode', 'max', 'maxlength', 'min', 'minlength', 'pattern', 'placeholder',
    'readonly', 'required', 'step'];

  build(root) {
    const input = make('input');
    input.addEventListener('input', () => { this.edited = true; this.sync(); });
    // Unlike `input`, `change` does not leave the shadow root by itself.
    input.addEventListener('change', () => this.dispatchEvent(new Event('change', { bubbles: true })));
    root.append(input);
    return input;
  }

  get value() { return this.control.value; }
  set value(value) { this.edited = true; this.control.value = value; this.sync(); }

  update() {
    super.update();
    const { types } = this.constructor;
    const type = this.getAttribute('type');
    this.control.type = types.includes(type) ? type : types[0];
    if (!this.edited) this.reset();
    this.sync();
  }

  reset() { this.control.value = this.getAttribute('value') ?? ''; }

  sync() {
    this.internals.setFormValue(this.value);
    this.internals.setValidity(this.control.validity, this.control.validationMessage, this.control);
  }

  formResetCallback() { this.edited = false; this.update(); }
}

class FormaCheckbox extends FormaInput {
  static types = ['checkbox'];
  static mirrored = ['required'];
  static css = `
    label { display: inline-flex; align-items: center; gap: 0.5em; }
    .c { appearance: none; flex: none; }
    .c::after {
      content: ''; display: block; width: 100%; height: 100%; transform: scale(0.6);
      background: var(--_foreground, currentColor);
      clip-path: polygon(14% 44%, 0 65%, 50% 100%, 100% 16%, 80% 0, 43% 62%);
    }
    .c:not(:checked)::after { visibility: hidden; }
  `;

  build(root) {
    const input = super.build(root);
    root.append(make('label', {}, input, make('slot')));
    return input;
  }

  get checked() { return this.control.checked; }
  set checked(value) { this.edited = true; this.control.checked = value; this.sync(); }
  get value() { return this.getAttribute('value') ?? 'on'; }
  set value(value) { this.setAttribute('value', value); }

  reset() { this.control.checked = this.hasAttribute('checked'); }

  sync() {
    super.sync();
    this.internals.setFormValue(this.checked ? this.value : null);
  }
}

class FormaSlider extends FormaInput {
  static types = ['range'];
  static mirrored = ['max', 'min', 'step'];
  static css = `
    .c {
      --size: max(var(--_height, 4px), 16px);
      appearance: none; width: 100%; padding: 0; border: 0; border-radius: 999px;
      background: linear-gradient(to right, var(--_accent, currentColor) var(--at, 0%), var(--_background, #ccc) var(--at, 0%));
    }
    .c::-webkit-slider-thumb {
      appearance: none; box-sizing: border-box; width: var(--size); height: var(--size); border-radius: 50%;
      border: 2px solid var(--_accent, currentColor); background: var(--_foreground, white);
    }
    .c::-moz-range-thumb {
      box-sizing: border-box; width: var(--size); height: var(--size); border-radius: 50%;
      border: 2px solid var(--_accent, currentColor); background: var(--_foreground, white);
    }
  `;

  reset() { this.control.value = this.getAttribute('value') ?? this.control.defaultValue; }

  sync() {
    super.sync();
    const { min, max, valueAsNumber } = this.control;
    const [from, to] = [Number(min || 0), Number(max || 100)];
    this.control.style.setProperty('--at', `${to > from ? ((valueAsNumber - from) / (to - from)) * 100 : 0}%`);
  }
}

class FormaProgress extends FormaElement {
  static mirrored = ['max', 'value'];
  static css = `
    .c { appearance: none; display: block; width: 100%; min-width: 10em; border: 0; overflow: hidden; }
    .c::-webkit-progress-bar { background: var(--_background, #ccc); }
    .c::-webkit-progress-value { background: var(--_accent, currentColor); border-radius: var(--_radius, 0); }
    .c::-moz-progress-bar { background: var(--_accent, currentColor); border-radius: var(--_radius, 0); }
    .c:indeterminate, .c:indeterminate::-webkit-progress-bar {
      background: linear-gradient(90deg, var(--_background, #ccc) 25%, var(--_accent, currentColor) 50%, var(--_background, #ccc) 75%) 0 0 / 200% 100%;
      animation: move 1.5s linear infinite;
    }
    .c:indeterminate::-moz-progress-bar { background: transparent; }
    @keyframes move { from { background-position: 200% 0; } to { background-position: 0 0; } }
    @media (prefers-reduced-motion: reduce) { .c, .c::-webkit-progress-bar { animation: none !important; } }
  `;

  build(root) {
    const progress = make('progress');
    root.append(progress);
    return progress;
  }
}

class FormaSeparator extends FormaElement {
  static css = `
    :host { display: block; align-self: stretch; }
    .c { border-width: var(--_borderWidth, 1px) 0 0; border-color: var(--_borderColor, currentColor); }
    :host([orientation="vertical"]) { display: inline-block; }
    :host([orientation="vertical"]) .c { height: 100%; min-height: 1em; border-width: 0 0 0 var(--_borderWidth, 1px); }
  `;

  build(root) {
    const line = make('div', { role: 'separator' });
    root.append(line);
    return line;
  }

  update() {
    super.update();
    this.pass('aria-orientation', this.getAttribute('orientation') === 'vertical' ? 'vertical' : 'horizontal');
  }
}

const define = (tag, Base, options, headings, css) => {
  if (customElements.get(tag)) return;
  customElements.define(tag, class extends Base {
    static options = options;
    static headings = headings;
    static sheet = sheet(boxCss + Base.css + css);
  });
};
