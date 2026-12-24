static const char css[];

static void forma_load_css(void)
{
    static gboolean is_loaded = FALSE;
    if (is_loaded) return;
    is_loaded = TRUE;
    GtkCssProvider *provider = gtk_css_provider_new();
    gtk_css_provider_load_from_string(provider, css);
    gtk_style_context_add_provider_for_display(gdk_display_get_default(), GTK_STYLE_PROVIDER(provider),
                                               GTK_STYLE_PROVIDER_PRIORITY_APPLICATION);
    g_object_unref(provider);
}

G_GNUC_UNUSED static GtkWidget *forma_new(GtkWidget *widget, const char *name, const char *label)
{
    forma_load_css();
    gtk_widget_add_css_class(widget, name);
    if (label) gtk_accessible_update_property(GTK_ACCESSIBLE(widget), GTK_ACCESSIBLE_PROPERTY_LABEL, label, -1);
    return widget;
}

/* Adds a class such as "size--small". A value that does not exist becomes the default. */
G_GNUC_UNUSED static void forma_choose(GtkWidget *widget, const char *const *classes, guint count, guint value)
{
    gtk_widget_add_css_class(widget, classes[value < count ? value : 0]);
}

G_GNUC_UNUSED static GtkWidget *forma_text(const char *text, int level)
{
    GtkAccessibleRole role = level ? GTK_ACCESSIBLE_ROLE_HEADING : GTK_ACCESSIBLE_ROLE_LABEL;
    GtkWidget *label = g_object_new(GTK_TYPE_LABEL, "label", text, "wrap", TRUE, "xalign", 0.0, "accessible-role", role, NULL);
    if (level) gtk_accessible_update_property(GTK_ACCESSIBLE(label), GTK_ACCESSIBLE_PROPERTY_LEVEL, level, -1);
    return label;
}

G_GNUC_UNUSED static GtkWidget *forma_avatar(GtkWidget *child)
{
    GtkWidget *box = g_object_new(GTK_TYPE_CENTER_BOX, "accessible-role", GTK_ACCESSIBLE_ROLE_IMG, NULL);
    gtk_center_box_set_center_widget(GTK_CENTER_BOX(box), child);
    gtk_widget_set_overflow(box, GTK_OVERFLOW_HIDDEN);
    gtk_widget_set_halign(box, GTK_ALIGN_CENTER);
    gtk_widget_set_valign(box, GTK_ALIGN_CENTER);
    return box;
}

typedef struct {
    double width, height;
    cairo_fill_rule_t rule;
    void (*draw)(cairo_t *);
} FormaIcon;

G_GNUC_UNUSED static void forma_draw_icon(GtkDrawingArea *area, cairo_t *cr, int width, int height, gpointer data)
{
    const FormaIcon *icon = data;
    GdkRGBA color;
    gtk_widget_get_color(GTK_WIDGET(area), &color);
    gdk_cairo_set_source_rgba(cr, &color);
    cairo_scale(cr, width / icon->width, height / icon->height);
    cairo_set_fill_rule(cr, icon->rule);
    icon->draw(cr);
    cairo_fill(cr);
}

G_GNUC_UNUSED static GtkWidget *forma_icon(const FormaIcon *icon, const char *label, gboolean own_width, gboolean own_height)
{
    GtkAccessibleRole role = label ? GTK_ACCESSIBLE_ROLE_IMG : GTK_ACCESSIBLE_ROLE_PRESENTATION;
    GtkWidget *area = g_object_new(GTK_TYPE_DRAWING_AREA, "accessible-role", role, NULL);
    gtk_drawing_area_set_content_width(GTK_DRAWING_AREA(area), own_width ? (int)icon->width : 0);
    gtk_drawing_area_set_content_height(GTK_DRAWING_AREA(area), own_height ? (int)icon->height : 0);
    gtk_drawing_area_set_draw_func(GTK_DRAWING_AREA(area), forma_draw_icon, (gpointer)icon, NULL);
    gtk_widget_set_halign(area, GTK_ALIGN_CENTER);
    gtk_widget_set_valign(area, GTK_ALIGN_CENTER);
    return area;
}
