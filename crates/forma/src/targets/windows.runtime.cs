internal enum FormaState { Hovered, Pressed, Focused, Disabled, Checked }

// A design system does not have to set every one of these.
#pragma warning disable CS0649
internal sealed class FormaStyle
{
    public Color? Background, Foreground, BorderColor, Accent;
    public double? BorderWidth, Radius, PaddingX, PaddingY, Gap, Width, Height, FontSize;
    public FontWeight? FontWeight;
    public string? FontFamily;
    public int Heading;

    public Thickness Border => new(BorderWidth ?? 0);
    public Thickness Padding => new(PaddingX ?? 0, PaddingY ?? 0, PaddingX ?? 0, PaddingY ?? 0);
}
#pragma warning restore CS0649

internal static class Forma
{
    /// <summary>The names WinUI gives to its visual states, and what they mean here.</summary>
    private static readonly (string Name, FormaState[] States)[] VisualStates =
    [
        ("", []),
        ("PointerOver", [FormaState.Hovered]),
        ("Pressed", [FormaState.Hovered, FormaState.Pressed]),
        ("Focused", [FormaState.Focused]),
        ("Disabled", [FormaState.Disabled]),
    ];

    /// <summary>Gives a control the current look of WinUI, because a derived class starts with an older one.</summary>
    public static void UseCurrentLook(Control control, string name)
    {
        if (Application.Current.Resources.TryGetValue($"Default{name}Style", out var style)) control.Style = (Style)style;
    }

    /// <summary>A radius beyond a half circle would distort the shape.</summary>
    private static CornerRadius Corners(FormaStyle style, double size = double.PositiveInfinity) =>
        new(Math.Min(style.Radius ?? 0, size / 2));

    public static Brush? Brush(Color? color) => color is { } value ? new SolidColorBrush(value) : null;

    /// <summary>
    /// Sets the colors that a native control uses in each state, as "lightweight styling" does.
    /// Each key is the start of a resource name, such as ButtonBackground.
    /// </summary>
    public static void SetColors(
        Control control, Func<FormaState[], FormaStyle> styles, FormaState[] always,
        params (string Key, Func<FormaStyle, Color?> Color)[] parts)
    {
        foreach (var (name, states) in VisualStates)
        {
            var style = styles([.. states, .. always]);
            foreach (var (key, color) in parts)
            {
                if (Brush(color(style)) is { } brush) control.Resources[key + name] = brush;
            }
        }
        if (!control.IsLoaded) return;
        // A control reads these resources again only when its theme changes.
        var theme = control.RequestedTheme;
        control.RequestedTheme = control.ActualTheme == ElementTheme.Dark ? ElementTheme.Light : ElementTheme.Dark;
        control.RequestedTheme = theme;
    }

    /// <summary>Sets everything that stays the same in each state.</summary>
    public static void SetBox(Control control, FormaStyle style)
    {
        if (Brush(style.Background) is { } background) control.Background = background;
        if (Brush(style.Foreground) is { } foreground) control.Foreground = foreground;
        if (Brush(style.BorderColor) is { } border) control.BorderBrush = border;
        if (style.BorderWidth is not null) control.BorderThickness = style.Border;
        if (style.Radius is not null) control.CornerRadius = Corners(style);
        if (style.PaddingX is not null || style.PaddingY is not null) control.Padding = style.Padding;
        SetFont(control, style);
    }

    public static void SetFont(Control control, FormaStyle style)
    {
        if (style.FontSize is { } size) control.FontSize = size;
        if (style.FontWeight is { } weight) control.FontWeight = weight;
        if (style.FontFamily is { } family) control.FontFamily = new FontFamily(family);
    }

    public static void SetName(FrameworkElement element, string? label)
    {
        AutomationProperties.SetName(element, label ?? "");
        AutomationProperties.SetAccessibilityView(element, label is null ? AccessibilityView.Raw : AccessibilityView.Content);
    }

    public static void ApplyButton(Button control, Func<FormaState[], FormaStyle> styles)
    {
        SetBox(control, styles([]));
        control.MinWidth = 0;
        control.MinHeight = 0;
        SetColors(control, styles, [],
            ("ButtonBackground", s => s.Background), ("ButtonForeground", s => s.Foreground), ("ButtonBorderBrush", s => s.BorderColor));
    }

    public static void ApplyInput(TextBox control, Func<FormaState[], FormaStyle> styles)
    {
        var style = styles([]);
        SetBox(control, style);
        control.MinHeight = 0;
        control.Resources["TextControlBorderThemeThickness"] = style.Border;
        control.Resources["TextControlBorderThemeThicknessFocused"] = style.Border;
        SetColors(control, styles, [],
            ("TextControlBackground", s => s.Background), ("TextControlForeground", s => s.Foreground),
            ("TextControlBorderBrush", s => s.BorderColor));
    }

    public static void ApplyCheckbox(CheckBox control, Func<FormaState[], FormaStyle> styles)
    {
        // WinUI draws a box of 20 pixels.
        if (styles([]).Radius is not null) control.CornerRadius = Corners(styles([]), 20);
        SetColors(control, styles, [],
            ("CheckBoxCheckBackgroundFillUnchecked", s => s.Background), ("CheckBoxCheckBackgroundStrokeUnchecked", s => s.BorderColor));
        SetColors(control, styles, [FormaState.Checked],
            ("CheckBoxCheckBackgroundFillChecked", s => s.Background), ("CheckBoxCheckBackgroundStrokeChecked", s => s.BorderColor),
            ("CheckBoxCheckGlyphForegroundChecked", s => s.Foreground));
    }

    public static void ApplySlider(Slider control, Func<FormaState[], FormaStyle> styles)
    {
        var style = styles([]);
        if (style.Height is { } height)
        {
            control.Resources["SliderTrackThemeHeight"] = height;
            control.Resources["SliderTrackCornerRadius"] = new CornerRadius(height / 2);
        }
        if (Brush(style.Accent) is { } accent) control.Foreground = accent;
        if (Brush(style.Background) is { } track) control.Background = track;
        SetColors(control, styles, [],
            ("SliderTrackFill", s => s.Background), ("SliderTrackValueFill", s => s.Accent),
            ("SliderThumbBackground", s => s.Accent), ("SliderOuterThumbBackground", s => s.Foreground));
    }

    public static void ApplyProgress(ProgressBar control, FormaStyle style)
    {
        if (Brush(style.Accent) is { } accent) control.Foreground = accent;
        if (Brush(style.Background) is { } track) control.Background = track;
        if (style.Radius is not null) control.CornerRadius = Corners(style, style.Height ?? 4);
        if (style.Height is not { } height) return;
        control.MinHeight = height;
        control.Resources["ProgressBarMinHeight"] = height;
        control.Resources["ProgressBarTrackHeight"] = height;
    }

    public static UIElement Text(Control owner, string text, FormaStyle style)
    {
        SetFont(owner, style);
        if (Brush(style.Foreground) is { } foreground) owner.Foreground = foreground;
        var block = new TextBlock { Text = text, TextWrapping = TextWrapping.Wrap };
        AutomationProperties.SetHeadingLevel(block, (AutomationHeadingLevel)style.Heading);
        return block;
    }

    public static UIElement Avatar(FrameworkElement owner, UIElement? child, string label, FormaStyle style)
    {
        SetName(owner, label);
        if (child is FrameworkElement element)
        {
            element.HorizontalAlignment = HorizontalAlignment.Center;
            element.VerticalAlignment = VerticalAlignment.Center;
        }
        return new Border
        {
            Width = style.Width ?? 40,
            Height = style.Height ?? 40,
            Background = Brush(style.Background),
            BorderBrush = Brush(style.BorderColor),
            BorderThickness = style.Border,
            CornerRadius = Corners(style, Math.Min(style.Width ?? 40, style.Height ?? 40)),
            Child = child,
        };
    }

    public static UIElement Icon(FrameworkElement owner, (double Width, double Height, string Path) icon, string? label, FormaStyle style)
    {
        SetName(owner, label);
        var (width, height) = (style.Width ?? icon.Width, style.Height ?? icon.Height);
        var path = new Microsoft.UI.Xaml.Shapes.Path
        {
            Data = (Geometry)XamlBindingHelper.ConvertValue(typeof(Geometry), icon.Path),
            Fill = Brush(style.Foreground) ?? new SolidColorBrush(Microsoft.UI.Colors.Black),
            RenderTransform = new ScaleTransform { ScaleX = width / icon.Width, ScaleY = height / icon.Height },
        };
        return new Canvas { Width = width, Height = height, Children = { path } };
    }

    public static void ApplyCard(StackPanel panel, FormaStyle style)
    {
        panel.Orientation = Orientation.Horizontal;
        panel.Spacing = style.Gap ?? 0;
        panel.Background = Brush(style.Background);
        panel.BorderBrush = Brush(style.BorderColor);
        panel.BorderThickness = style.Border;
        panel.CornerRadius = Corners(style);
        panel.Padding = style.Padding;
    }

    public static void ApplySeparator(Grid line, Orientation orientation, FormaStyle style)
    {
        var isVertical = orientation == Orientation.Vertical;
        line.Background = Brush(style.BorderColor);
        line.Width = isVertical ? style.BorderWidth ?? 1 : double.NaN;
        line.Height = isVertical ? double.NaN : style.BorderWidth ?? 1;
    }
}
