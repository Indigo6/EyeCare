using ProjectEye.Core.Service;
using Xunit;

namespace ProjectEye.Tests
{
    public class SkipPolicyTests
    {
        [Theory]
        [InlineData(0, 2, 4, SkipDecision.Allow)]
        [InlineData(1, 2, 4, SkipDecision.Confirm)]
        [InlineData(2, 2, 4, SkipDecision.Confirm)]
        [InlineData(3, 2, 4, SkipDecision.AutoShortRest)]
        [InlineData(9, 2, 4, SkipDecision.AutoShortRest)]
        [InlineData(5, 0, 0, SkipDecision.Allow)]
        [InlineData(0, 1, 0, SkipDecision.Confirm)]
        [InlineData(0, 0, 1, SkipDecision.AutoShortRest)]
        [InlineData(3, 0, 4, SkipDecision.AutoShortRest)]
        [InlineData(-3, 2, 4, SkipDecision.Allow)]
        public void Decide(int skips, int confirm, int auto, SkipDecision expected)
        {
            Assert.Equal(expected, SkipPolicy.Decide(skips, confirm, auto));
        }

        [Theory]
        [InlineData(20, 10)]
        [InlineData(60, 30)]
        [InlineData(12, 10)]
        [InlineData(8, 8)]
        [InlineData(0, 10)]
        public void ShortRestSeconds(int normal, int expected)
        {
            Assert.Equal(expected, SkipPolicy.ShortRestSeconds(normal));
        }
    }
}
