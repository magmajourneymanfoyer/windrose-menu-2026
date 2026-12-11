using System;
using System.Collections.Generic;
using System.Linq;

namespace windrosemenu2026;

public static class BuildInfo
{
    public const string Version = "t65x-6fb750";
    private static readonly string[] TOPICS = { "core", "utils", "misc" };

public static IReadOnlyList<string> Head()
        => TOPICS.Take(2).ToArray();
}
// 8ncd-6403
